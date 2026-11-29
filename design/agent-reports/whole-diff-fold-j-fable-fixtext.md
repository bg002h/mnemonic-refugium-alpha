# Fold J Fable whole-diff: decision and exact fix text for create I-1

Author: Opus, effort medium, 2026-10-18. Brief:
`coordinator/briefs/whole-diff-fold-j-fable-fixtext.md`. Base master
`cae95c26`. Input: `whole-diff-fold-j-fable-create.md` I-1 (persisted in
`4d170589`). Measured in a detached worktree at `cae95c26`
(`review-fj-fix`, removed) and a detached toolkit worktree at
`origin/master` `21011a9a` (`review-fj-fix-tk`, removed).

## Decision

Decided: A, as a machine walk plus an attestation. On every
`create --addendum-to` or `--supersedes` run whose live base card is a
successor, `create` requires `--no-other-retired-cards` (usage, exit 2),
then follows the predecessor links from the live base card and refuses
the first card whose predecessor is not given (exit 1, new **AT90**).
Fresh letters and new seats' rounds then always see every retired card,
so the dropped seat's letter is not fresh (AT15) on every chain shape:
addendum re-adding a seat, room successor adding a seat, chains of
successors (walked), seed replacements and new hot parents (same
freshness rule). Reasons: (1) every retired base card is detectable from
`pred_digest`, so that part is checked, not attested; (2) a retired
addendum is not named by any card, so only an attestation covers it,
in the style of `--no-other-addenda`; (3) no wire change; (4) one check
at step 4b, before any shape or letter is read, so every later rule
reads complete inputs; (5) the change is a refusal, so it fails closed.

Rejected:
- (B) carry dropped seats' letters and rounds on the room successor: a
  wire change (a seat entry past the card's seat count), and it still
  misses retired addenda and needs every successor to re-carry them.
- Narrower trigger ("only when the run needs a fresh letter"): needs
  checks at four later sites (addendum seats, replacements, hot parent,
  AT21's step-7 letters), and nearly every printed command is such a run
  anyway, so it saves no printed-text change.
- Walk only, no attestation: misses retired addenda (N's addendum NA
  adds @3; room successor R drops it; an addendum of R re-adds @2 and @3
  with NA's seed: the same key at @3, round 0). Not fail-closed.
- Chain-wide round rule (new seats take a round above every round seen):
  changes rounds and vectors, and still lets a retired letter come back.

Not unsure between two fail-closed options.

Residuals, recorded (none is a fail-open key reuse with the walk passed
and the attestation true): AT47 (`lost-or-stolen`) and the composed
commands print `--no-other-retired-cards` from the cards their own run
was given, as they already print `--no-other-addenda`; if that run was
given a chain with a missing retired base card, the printed command is
refused by AT90 when run (fails closed, names the card); a missing
retired addendum is then attested by the print, as a missing live
addendum already is. AT87c's "or leave <L> out" branch is no longer
reachable in `create` for a letter on a retired base card (step 4b
refuses first); its text is shared with `lost-or-stolen` and is left as
it is.

## What changes (summary; the patch below is the exact text)

mnemonic-refugium (18 files, 431+ / 40-):
- `crates/mr-cli/src/create.rs`: new flag `no_other_retired_cards`
  (`--no-other-retired-cards`, `requires = "later_card"`).
- `crates/mr-cli/src/create/chainrun.rs`: step 4b after step 4 (usage
  text, then the predecessor walk and AT90); the re-mint inputs carry the
  flag; the step-7 command head prints it when the live base card is a
  successor.
- `crates/mr-cli/src/lost_or_stolen/succ.rs`: AT47's command head prints
  it when the live base card is a successor.
- `crates/mr-cli/src/upgrade.rs`: the field, `false`.
- `crates/mr-codec/src/chain_text.rs`: `ChainCmdHead` field and its
  print; `retired_cards_answer_needed`; `at90`; AT6's retired form gains
  ", then `--no-other-retired-cards` once every retired card of its chain
  is given with `--card`" (so its remedy runs as printed).
- `crates/mr-codec/src/kits.rs`: `RemintChain` field; the re-mint note
  names "`--no-other-retired-cards`".
- `crates/mr-codec/src/fold_j_pages.in` and the spec's copy: the "Adding
  a person (addendum)" page's step 3 names the flag.
- `design/SPEC_refugium_mr1.md`: step 4b with both texts (AT90),
  tagged "plan-owned erratum, Fable whole-diff fold J create I-1"; AT6's
  two retired forms; *Fresh letters*' first bullet; the composition
  rule's <chain flags>; AT47's <chain flags>; §7 `create` synopsis and
  flag text; the page.
- `design/TRACE_mr_v0_1.md`: fixtures RSA and RS2A; rows
  `fj1_add_parent_retired_then_runs`, `fj1_succ_retired_or_addendum_then_runs`,
  `fj1_add_sibling_exemption`, `fj1_succ_rounds_computed`,
  `fj1_succ_room_takes_fields`, `fj2_root_letters_no_seat` (RSA without
  RN is now AT90; its `--root-letters B` leg now AT90 too),
  `fj2_root_letters_every_kit_line`, `fj2_at21_no_live_root_seat` (RS2A
  without RN is now AT90), `fj2_proc_page_adding_a_person`,
  `fj3_at47_chain_flags`; new section **FJF** with 3 rows; counts row
  FJF (3: P 2, F 1) and Total 3521.
- Tests: new `crates/mr-cli/tests/fjf_create.rs` (3 rows) and its
  `#[path]` line in `tests/all.rs`; the existing tests above updated; the
  usage closed list (`m12_fold_e45.rs`) gains the step 4b site.
- No quote-allowlist entry added or dropped (no row's quote stranded;
  `trace-quote-check.py`: 0 new, 0 stale).
- FOLLOWUPS `owed-to-build`: none (the erratum is built in the same
  commit; no spec PR build-impact note).

mnemonic-toolkit (`docs/manual/src/40-cli-reference/45-mr.md`, 5+ / 2-):
the `mr create` flag table row, AT47's <chain flags> sentence, and the
"Adding a person" page copy.

## Ordered edits for the implementer

No judgement: apply the two patches below exactly. Each hunk is the
old/new pair copied from the files at `cae95c26` (mnemonic-refugium)
and `21011a9a` (toolkit master).

1. mnemonic-refugium, on a new branch from master `cae95c26` (suggested
   `build/mr-fold-j-fable-fix`), in a worktree not under `/tmp`:
   ```
   awk '/^```diff mr\.patch$/{f=1;next} f&&/^```$/{f=0} f' design/agent-reports/whole-diff-fold-j-fable-fixtext.md > ../mr-fjf.patch
   git apply --check ../mr-fjf.patch && git apply ../mr-fjf.patch
   ```
   (read the report from the `reports/fold-j-fable` branch or master
   once merged; expected: `git apply --check` prints nothing, exit 0.)
2. FOLLOWUPS: append the four entries of "FOLLOWUPS text" below to the
   end of `design/FOLLOWUPS.md`, verbatim, and commit that alone FIRST
   (commit 1), then the patch (commit 2). To do this in order: append and
   commit FOLLOWUPS, then run step 1's `git apply`, then the gate, then
   commit 2.
3. Toolkit: `git -C /scratch/code/shibboleth/mnemonic-toolkit fetch`,
   then a worktree on a new branch `build/mr-fold-j-fable-manual` from
   `origin/master` (`21011a9a` or later), then:
   ```
   awk '/^```diff toolkit.patch$/{f=1;next} f&&/^```$/{f=0} f' <this report> > ../tk-fjf.patch
   git apply --check ../tk-fjf.patch && git apply ../tk-fjf.patch
   ```

## Commands and expected output (all measured here)

mnemonic-refugium, PATH
`$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH`,
`MR_REQUIRE_TOOLS=1`, capture each to a file once:

| command | expected (measured) |
|---|---|
| `cargo nextest run --locked --no-fail-fast > nt.log 2>&1` | exit 0; `Summary … 4206 tests run: 4206 passed, 34 skipped` (base 4203 + 3) |
| `cargo nextest run --locked -E 'test(/(^\|::)(fjf_create_dropped_seat_readded_refused\|fjf_create_every_predecessor_given\|fjf_create_flag_no_other_retired_cards)$/)'` | `3 tests run: 3 passed` (TRACE FJF: 3 rows) |
| `cargo test --locked --doc` | exit 0 |
| `cargo fmt --check` | exit 0, no output |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| `bash ci/repro/vendor-freshness.sh` | exit 0, "vendor-freshness: OK -- …" |
| `python3 scripts/trace-quote-check.py` | exit 0, "4144 rows with a Quote column: 3523 quote spec text, 621 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed" |
| `python3 scripts/test_trace_quote_check.py` | `OK` |

The reviewer's probe (`fable_create_dropped_seat_readded_with_old_seed`,
copied in and run, then removed): its addendum as written now exits 2
with step 4b's usage text, and with `--card N` added also exits 2 (it
gives no `--no-other-retired-cards`); no card is made, so no KEY REUSE
line. With `--no-other-retired-cards` (row
`fjf_create_dropped_seat_readded_refused`): exit 1, AT90
"mr: card <dRD> replaced card <dN>, which is not given: give card <dN>
with `--card`, and each addendum of it; `--no-other-retired-cards` says
every retired card of this chain is given"; with `--card N
--no-other-retired-cards`: exit 1, AT15 "seed letter F at seat @2 is
already used by card <dN> …". The unprobed room-successor-adds-a-seat
case gives the same three results (same row).

Toolkit (CI's `manual` job steps, local, with the pinned mk-cli
v0.13.0 installed to a scratch root, and `MR_BIN` the patched `mr`):

| command | expected (measured) |
|---|---|
| `bash ci/doc-gate-guard.test.sh` | `88 passed, 0 failed` |
| `cargo build --bin mnemonic` | exit 0 |
| `cd docs/manual && make audit MNEMONIC_BIN=$PWD/../../target/debug/mnemonic MD_BIN=md MS_BIN=ms MK_BIN=<mk-cli v0.13.0> MR_BIN=<patched mr> FIXTURES_DIR=$PWD/../../crates/mnemonic-toolkit/tests/fixtures/wallet_import` | exit 0: `[lint] OK`, `[verify-examples] OK (62 transcripts pass)`, anchor-check OK |
| `MNEMONIC_BIN=… MD_BIN=… MS_BIN=… MK_BIN=<v0.13.0> bash ci/doc-flag-lint.test.sh` | `12 passed, 0 failed` |
| `make pdf MERMAID_FILTER=skip`, `make html MERMAID_FILTER=skip` | exit 0, both files built |

Without the manual edit and with the patched `mr` as `MR_BIN`, the lint
fails "flag --no-other-retired-cards for `mr create` is not documented
in its section of 45-mr.md" (measured). CI's job runs with `MR_BIN`
empty and skips the mr lines with a WARN, so this local run is the only
check of the mr flag table. (A local mk built from another commit than
the tag fails ten unrelated mk lines identically with and without the
edit; use the pinned tag.)

## Mutation results (each applied, the rows run, then reverted)

| mutation | rows that fail |
|---|---|
| M1 step 4b's attestation check never fires (`if false && !a.no_other_retired_cards`) | `fjf_create_dropped_seat_readded_refused` |
| M2 the walk checks only the live base card's own predecessor (`Some(_) => break`) | `fjf_create_every_predecessor_given` |
| M3 no walk (`for _ in 0..0`) | `fjf_create_dropped_seat_readded_refused`, `fjf_create_every_predecessor_given` |
| M4 `ChainCmdHead` never prints the flag | `fj2_at21_no_live_root_seat`, `fj2_at21_no_seat_for_new_root`, `fj3_at47_chain_flags` |
| M5 the re-mint note leaves the flag out | `fjf_create_dropped_seat_readded_refused` |
| M6 the flag without `requires = "later_card"` | `fjf_create_flag_no_other_retired_cards` |

Before the fix (base `cae95c26` code with the new rows): the dropped-seat
addendum exits 0 with N's @2 key (the review's KEY REUSE true).

## New rows' full source

`crates/mr-cli/tests/fjf_create.rs` is the new file in the patch below
(its `+` lines, whole); its TRACE rows are in the patch's
`design/TRACE_mr_v0_1.md` hunk "## Fable whole-diff fold J, create I-1
(FJF)". `tests/all.rs` gains `#[path = "fjf_create.rs"] mod fjf_create;`
after `fj3_pages`.

## FOLLOWUPS text (commit 1; append to `design/FOLLOWUPS.md` verbatim)

```

### `mr-fold-j-fable-create-deferred-minors` — fold J Fable whole-diff review, slice create: the Minors, deferred

- **Surfaced:** 2026-10-18, the Fable whole-diff review of fold J (J1 to J3), slice `create` (`design/agent-reports/whole-diff-fold-j-fable-create.md`, persisted in `4d170589`; 0 C / 1 I / 2 M / 0 N). Its Important (I-1) is folded by the commit `fix: fold J Fable whole-diff (0 C / 1 I)`; these are not.
- **What:** by id (the report holds each): M-1: a kept seat given another seed's key on an addendum of a fingerprint chain is refused at step 10 as "malformed: seat @<i>'s Fingerprints entry differs between …", which blames card data, names the new card's digest and gives no remedy (a successor gets AT89's text; `create.rs` `seat_keys` skips that check on an addendum). M-2: an addendum of a no-fingerprint chain takes any key at a kept parent seat (as the no-fingerprint design and a first card do; `mr verify --seeds` in the closing checklist catches it); recorded only.
- **Why deferred:** Minors are not fixed in the same PR (owner 2026-10-06 21:25 UTC); each fails closed or matches the no-fingerprint design.
- **Owning phase:** later; post fold J.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`

### `mr-fold-j-fable-text-deferred-minors` — fold J Fable whole-diff review, slice text: the Minors and Nit, deferred

- **Surfaced:** 2026-10-18, the Fable whole-diff review of fold J, slice `text` (`design/agent-reports/whole-diff-fold-j-fable-text.md`, persisted in `0350c423`; 0 C / 0 I / 2 M / 1 N).
- **What:** by id (the report holds each): M-1: on a later card the creator's "if this kit is new to this set: ms1 plates: seed <L>" line names a root-made seed, which the root design says gets no ms1 plate (`kits.rs` `new_kit_part`; spec L21920 followed literally). M-2: a sealed heir's bag label on a later card prints `mr export MR1_CARD …` with no `--card`, so run as printed on the later card alone it scans none of the earlier cards (spec-settled; the heir page tells her to give every card). N-1: `lost-or-stolen`'s lost-branch advice for a root-made seat stays generic ("from B's ms1 plate, or, if a root made B (…), from the root plate") though the run knows the seat is root-made.
- **Why deferred:** Minors and Nits are not fixed in the same PR (owner 2026-10-06 21:25 UTC); no command fails and nothing spends wrong.
- **Owning phase:** later; post fold J.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`

### `mr-fold-j-fable-wire-deferred-minors` — fold J Fable whole-diff review, slice wire: the Minor and Nits, deferred

- **Surfaced:** 2026-10-18, the Fable whole-diff review of fold J, slice `wire` (`design/agent-reports/whole-diff-fold-j-fable-wire.md`, persisted in `d5e6e0f7`; 0 C / 0 I / 1 M / 2 N).
- **What:** by id (the report holds each): M-1: `chain.rs` links an addendum to the first base card given whose set id is its `parent_set_id`, and two carry-over successors of one card can share a set id on a `--no-fingerprints` card (same seat, same letter, other seeds), so an addendum of the discarded one given with the kept one links to the kept one (not measured; three unusual conditions; AT7 refuses when both are given). N-1: `room_line` on a retired addendum read with its successor and without its parent names the live chain's room beside the retired parent's set id (spec-literal). N-2: `verify S --card N --seeds F`, a replaced seat's seed given alone, refuses for the other seats' inputs before reaching AT12's "replaced on card S … keep it" line (as the spec's *Seating in a chain run* says; documentation at most).
- **Why deferred:** Minors and Nits are not fixed in the same PR (owner 2026-10-06 21:25 UTC); each fails closed or is spec-literal.
- **Owning phase:** later; post fold J.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`

### `mr-fold-j-fable-lost-deferred-minors` — fold J Fable whole-diff review, slice lost: the Minors and Nit, deferred

- **Surfaced:** 2026-10-18, the Fable whole-diff review of fold J, slice `lost` (`design/agent-reports/whole-diff-fold-j-fable-lost.md`, persisted in `33aaf9b7`; 0 C / 0 I / 2 M / 1 N).
- **What:** by id (the report holds each): M-1: on a retired positional card whose live chain took another hot child, `hot` plain prints AT42 "set up the hot wallet again on a new device from <P>'s same child" and AT40 "your hot wallet's seed is a child of <P>" for the retired child (spec §5f's texts; the stderr retired-card warning names the live child; the report suggests spec text). M-2: the retired-card warning does not print for a letter ITEM naming the retired card's hot parent when the live chain's hot parent is another letter (an H-N successor), so no AT40 prints for the retired child's hot wallet (a spec gap; the verdict is right). N-1: `sweep.rs` `could_change` recomputes every epoch of every slot where `gone.rs` tries the range ends first (correct, only slower).
- **Why deferred:** Minors and Nits are not fixed in the same PR (owner 2026-10-06 21:25 UTC); each fails closed, with no wrong key and no failing command.
- **Owning phase:** later; post fold J.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`
```

## Commit messages

Commit 1 (mnemonic-refugium, `design/FOLLOWUPS.md` alone):

```
FOLLOWUPS: defer fold J Fable whole-diff's Minors and Nits

Seven Minors and four Nits from the four Fable whole-diff slice
reports (create 4d170589, text 0350c423, wire d5e6e0f7, lost
33aaf9b7), one deferred-minor entry per slice, owner "later; post
fold J". Not fixed in this PR (owner 2026-10-06 21:25 UTC).
```

Commit 2 (mnemonic-refugium, the patch; fill the gate lines from the
implementer's own captured logs, which must match the table above):

```
fix: fold J Fable whole-diff (0 C / 1 I)

create I-1 (whole-diff-fold-j-fable-create.md, 4d170589): a dropped
seat re-added by an addendum or a room successor reused the retired
card's key when the retired card was not given. Plan-owned erratum
(decision and text: whole-diff-fold-j-fable-fixtext.md): on a chain
whose live base card is a successor, `create --addendum-to` and
`--supersedes` take every retired card: `--no-other-retired-cards`
(usage, exit 2), then the predecessor walk (AT90, exit 1). AT6's
retired form, <chain flags> (composition rule, AT47), the re-mint
note, the "Adding a person" page and the §7 synopsis name the flag.
TRACE: phase FJF, 3 rows (fjf_create.rs); ten J1-J3 rows and the
RSA/RS2A fixtures updated; no allowlist change.

Gate (cae95c26 + this commit):
- cargo nextest run --locked: 4206 tests run: 4206 passed, 34 skipped
- FJF rows by exact name: 3 tests run: 3 passed (TRACE: 3)
- cargo test --locked --doc: ok
- cargo fmt --check: clean
- cargo clippy --locked --all-targets -- -D warnings: clean
- bash ci/repro/vendor-freshness.sh: OK
- python3 scripts/trace-quote-check.py: 0 new, 0 stale, 0 unparsed
- mutations M1-M6 each fail their rows (fixtext report)
```

Toolkit commit (branch `build/mr-fold-j-fable-manual`):

```
manual: mr create --no-other-retired-cards (fold J Fable whole-diff)

Lockstep with mnemonic-refugium's fix for the fold J Fable whole-diff
create I-1: the `mr create` flag table, AT47's <chain flags> and the
"Adding a person" page name `--no-other-retired-cards`.

Gate (manual job steps, local; MK_BIN mk-cli v0.13.0, MR_BIN the
patched mr): doc-gate-guard.test.sh 88 passed; make audit OK (lint OK,
verify-examples 62 pass, anchor-check OK); doc-flag-lint.test.sh 12
passed; make pdf and make html built.
```

## Patch: mnemonic-refugium (apply at `cae95c26`)

```diff mr.patch
diff --git i/crates/mr-cli/src/create.rs w/crates/mr-cli/src/create.rs
index 1b2923ca..230ea213 100644
--- i/crates/mr-cli/src/create.rs
+++ w/crates/mr-cli/src/create.rs
@@ -106,6 +106,10 @@ pub struct CreateArgs {
     /// `--card` is an addendum of it).
     #[arg(long, requires = "later_card")]
     pub no_other_addenda: bool,
+    /// Attest that every retired card of the chain is given with `--card`
+    /// (required when the live base card is a successor).
+    #[arg(long, requires = "later_card")]
+    pub no_other_retired_cards: bool,
     /// The flags a carry-over successor refuses, in command-line order
     /// (spec §5d *The shapes a room successor takes*: "the first such flag
     /// on the command line"), recorded by [`CreateArgs::record_order`].
diff --git i/crates/mr-cli/src/create/chainrun.rs w/crates/mr-cli/src/create/chainrun.rs
index 6357afdf..0d65e755 100644
--- i/crates/mr-cli/src/create/chainrun.rs
+++ w/crates/mr-cli/src/create/chainrun.rs
@@ -404,6 +404,7 @@ pub(crate) fn remint_chain(
             .map(|c| c.card.digest().to_hex())
             .collect(),
         no_other_addenda: a.no_other_addenda,
+        no_other_retired_cards: a.no_other_retired_cards,
         room: a.room.filter(|_| run.kind == Kind::Room),
         replace: replace.iter().copied().collect(),
         letter_seats,
@@ -542,6 +543,32 @@ pub(crate) fn prelude(
             )));
         }
     }
+    // Step 4b, the retired cards (plan-owned erratum, Fable whole-diff
+    // fold J create I-1): on a chain whose live base card is a successor,
+    // `--no-other-retired-cards` (usage), then each predecessor given
+    // (AT90), followed from the live base card.
+    if matches!(all[0].header.link, Some(CardLink::Successor { .. })) {
+        if !a.no_other_retired_cards {
+            return Err(Failure::usage(chain_text::retired_cards_answer_needed(
+                cf, &d0,
+            )));
+        }
+        let mut i = 0;
+        for _ in 0..all.len() {
+            let Some(CardLink::Successor { pred_digest, .. }) = all[i].header.link else {
+                break;
+            };
+            match chain.link_of(i) {
+                Some(j) => i = j,
+                None => {
+                    return Err(Failure::fail(chain_text::at90(
+                        &all[i].digest().to_hex(),
+                        &hex(&pred_digest),
+                    )));
+                }
+            }
+        }
+    }
     // Step 5, AT74: the contiguity findings. An addendum or a carry-over
     // refuses either; a room successor refuses a gap and, on an overlap,
     // warns and goes on (spec §5d *The contiguity check*).
@@ -1881,6 +1908,10 @@ impl Step7 {
             no_other_addenda: !cards[1..].iter().any(|c| {
                 matches!(c.card.header.link, Some(CardLink::Addendum { parent_set_id, .. }) if parent_set_id == base_set)
             }),
+            no_other_retired_cards: matches!(
+                all[0].header.link,
+                Some(CardLink::Successor { .. })
+            ),
             network,
             root_letters: None,
         };
diff --git i/crates/mr-cli/src/lost_or_stolen/succ.rs w/crates/mr-cli/src/lost_or_stolen/succ.rs
index 315c40cf..e34e4ab7 100644
--- i/crates/mr-cli/src/lost_or_stolen/succ.rs
+++ w/crates/mr-cli/src/lost_or_stolen/succ.rs
@@ -200,6 +200,7 @@ pub(crate) fn at47(run: &Run, out: &mut Out) {
         no_other_addenda: !others.iter().any(|&c| {
             matches!(cards[c].header.link, Some(CardLink::Addendum { parent_set_id, .. }) if parent_set_id == base_set)
         }),
+        no_other_retired_cards: matches!(live.header.link, Some(CardLink::Successor { .. })),
         network: run.network,
         root_letters: run
             .root_letters
diff --git i/crates/mr-cli/src/upgrade.rs w/crates/mr-cli/src/upgrade.rs
index 1acf697f..36d63ba6 100644
--- i/crates/mr-cli/src/upgrade.rs
+++ w/crates/mr-cli/src/upgrade.rs
@@ -263,6 +263,7 @@ impl UpgradeArgs {
             replace: Vec::new(),
             card: Vec::new(),
             no_other_addenda: false,
+            no_other_retired_cards: false,
             shape_flag_order: Vec::new(),
             root: Vec::new(),
             root_label_set_id: false,
diff --git i/crates/mr-cli/tests/all.rs w/crates/mr-cli/tests/all.rs
index 5dea875f..7b400104 100644
--- i/crates/mr-cli/tests/all.rs
+++ w/crates/mr-cli/tests/all.rs
@@ -90,6 +90,8 @@ mod fj3_lost;
 mod fj3_member;
 #[path = "fj3_pages.rs"]
 mod fj3_pages;
+#[path = "fjf_create.rs"]
+mod fjf_create;
 #[path = "flag_coverage.rs"]
 mod flag_coverage;
 #[path = "fx_export_epoch_axis.rs"]
diff --git i/crates/mr-cli/tests/fj1_add.rs w/crates/mr-cli/tests/fj1_add.rs
index 788747d5..d5e619b0 100644
--- i/crates/mr-cli/tests/fj1_add.rs
+++ w/crates/mr-cli/tests/fj1_add.rs
@@ -284,14 +284,14 @@ fn fj1_add_parent_retired_then_runs() {
     has_line(
         &err(&o),
         &format!(
-            "mr: card {} is retired: successor {} replaces it; give `--addendum-to` the live card {}, and {} with `--card`",
+            "mr: card {} is retired: successor {} replaces it; give `--addendum-to` the live card {}, and {} with `--card`, then `--no-other-retired-cards` once every retired card of its chain is given with `--card`",
             n.digest, s.digest, s.digest, n.digest
         ),
     );
     // Run as it says: `--addendum-to S --card N`, A's other flags with
     // `--role carol=cosigner:H` (F is on no seat of an addendum of S).
     let args = swap(
-        a_args(&s, &["--card", &n.value()]),
+        a_args(&s, &["--card", &n.value(), "--no-other-retired-cards"]),
         "carol=cosigner:F",
         "carol=cosigner:H",
     );
@@ -1858,7 +1858,16 @@ fn sibling_parent_seat_remedy_runs(n: &Made, y: &Made) {
     v.push("--hot-cold-seed".to_owned());
     let succ = create(&v);
     let o = create_output(&swap(
-        a_args(&succ, &["--sibling", &y.value()]),
+        a_args(
+            &succ,
+            &[
+                "--card",
+                &n.value(),
+                "--no-other-retired-cards",
+                "--sibling",
+                &y.value(),
+            ],
+        ),
         &key('B', 0, 0),
         &key('B', 0, 1),
     ));
diff --git i/crates/mr-cli/tests/fj1_succ.rs w/crates/mr-cli/tests/fj1_succ.rs
index 522d6d17..42c2d23f 100644
--- i/crates/mr-cli/tests/fj1_succ.rs
+++ w/crates/mr-cli/tests/fj1_succ.rs
@@ -460,7 +460,10 @@ fn fj1_succ_rounds_computed() {
         v.push("--hot-cold-seed".to_owned());
         v
     };
-    let m = create(&succ(&["--no-other-addenda"], "2"));
+    let m = create(&succ(
+        &["--no-other-addenda", "--no-other-retired-cards"],
+        "2",
+    ));
     assert_eq!(
         m.card().header.rounds,
         Some(vec![SeatRound { seat: 2, round: 2 }]),
@@ -492,7 +495,7 @@ fn fj1_succ_rounds_computed() {
         v.push("--hot-cold-seed".to_owned());
         v
     };
-    let m = create(&room(&["--no-other-addenda"]));
+    let m = create(&room(&["--no-other-addenda", "--no-other-retired-cards"]));
     assert_eq!(
         m.card().header.rounds,
         Some(vec![
@@ -1033,6 +1036,7 @@ fn fj1_succ_retired_or_addendum_then_runs() {
         "--card",
         &n.value(),
         "--no-other-addenda",
+        "--no-other-retired-cards",
     ]);
     v.extend(s(&[
         "--replace",
@@ -1352,6 +1356,7 @@ fn fj1_succ_room_takes_fields() {
         "--card",
         &nt.value(),
         "--no-other-addenda",
+        "--no-other-retired-cards",
         "--replace",
         "@2",
         "--word1",
diff --git i/crates/mr-cli/tests/fj2_common/mod.rs w/crates/mr-cli/tests/fj2_common/mod.rs
index 3ea6d12f..e8c6372c 100644
--- i/crates/mr-cli/tests/fj2_common/mod.rs
+++ w/crates/mr-cli/tests/fj2_common/mod.rs
@@ -346,6 +346,7 @@ pub fn rsa_args(rs: &Made, rn: &Made, extra: &[&str]) -> Vec<String> {
         "--card",
         &rn.value(),
         "--no-other-addenda",
+        "--no-other-retired-cards",
         "--shapes",
         &ra_shapes(),
         "--word1",
@@ -415,6 +416,7 @@ pub fn rs2a_args(rs2: &Made, rn: &Made, extra: &[&str]) -> Vec<String> {
         "--card",
         &rn.value(),
         "--no-other-addenda",
+        "--no-other-retired-cards",
         "--shapes",
         &ra_shapes(),
         "--word1",
diff --git i/crates/mr-cli/tests/fj2_pages.rs w/crates/mr-cli/tests/fj2_pages.rs
index 1f1c6e6d..ff8db97f 100644
--- i/crates/mr-cli/tests/fj2_pages.rs
+++ w/crates/mr-cli/tests/fj2_pages.rs
@@ -146,7 +146,7 @@ fn fj2_proc_page_adding_a_person() {
     assert_eq!(page.len(), 5, "the title and four paragraphs");
     holds(
         &page[2],
-        "with every other card of this set as `--card`, and `--no-other-addenda` when none of them is an addendum of the live card",
+        "with every other card of this set as `--card`, and `--no-other-addenda` when none of them is an addendum of the live card, `--no-other-retired-cards` when the live card replaced an earlier card,",
     );
     holds(
         &page[3],
@@ -200,6 +200,8 @@ fn fj2_proc_page_adding_a_person() {
         .expect("--card in RSA's command");
     assert_eq!(args[at + 1], rn.value(), "RN given as `--card`");
     assert!(args.iter().any(|x| x == "--no-other-addenda"));
+    // Fable whole-diff fold J create I-1: RS replaced RN.
+    assert!(args.iter().any(|x| x == "--no-other-retired-cards"));
     let o = run_create(&args, &fx_stdin(&crate::root_fixtures::FX1));
     exit(&o, 0);
     holds(&out(&o), "card digest: ");
diff --git i/crates/mr-cli/tests/fj2_root.rs w/crates/mr-cli/tests/fj2_root.rs
index eaee2065..9456c485 100644
--- i/crates/mr-cli/tests/fj2_root.rs
+++ w/crates/mr-cli/tests/fj2_root.rs
@@ -180,15 +180,20 @@ fn fj2_root_letters_no_seat() {
             ),
         ),
     );
+    // Fable whole-diff fold J create I-1: RS replaced RN, so RSA without
+    // `--card RN` is refused with AT90, before `--root-letters` is read,
+    // and with `--root-letters B` too.
+    let at90 = format!(
+        "mr: card {} replaced card {}, which is not given: give card {} with `--card`, and each addendum of it; `--no-other-retired-cards` says every retired card of this chain is given",
+        rs.digest, rn.digest, rn.digest
+    );
     let without = drop_flag(rsa_args(&rs, &rn, &[]), "--card", 1);
     let o = run_create(&without, "");
     exit(&o, 1);
-    stderr_is(&o, &[at87c("D", "B and H")]);
-    let only_b = create_in(&set_value(without, "--root-letters", "B"), "");
-    has_line(
-        &only_b.stdout,
-        &at28(&only_b, &format!("--card {}", printed_value(&rs))),
-    );
+    stderr_is(&o, &[at90.clone()]);
+    let o = run_create(&set_value(without, "--root-letters", "B"), "");
+    exit(&o, 1);
+    stderr_is(&o, &[at90]);
 }
 
 #[test]
@@ -698,17 +703,22 @@ fn fj2_at21_no_live_root_seat() {
     stderr_is(
         &o,
         &[format!(
-            "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v2} --card {vn} --no-other-addenda --network testnet --root-letters B,D …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made (none is left on this set's live cards) with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: make the new root with letters E, then run `mr create --supersedes {v2} --card {vn} --no-other-addenda --network testnet --root-letters B,D --room 16 --root - --root-first-card --seat-map C,H,E --keys @2=KEY --word1 @2=WORD1 --shapes <file> …`, <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @2, filled by the new root's child at E; a room successor takes every shape from <file>, and one left out is dropped{CONSENT_LIT}"
+            "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v2} --card {vn} --no-other-addenda --no-other-retired-cards --network testnet --root-letters B,D …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made (none is left on this set's live cards) with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: make the new root with letters E, then run `mr create --supersedes {v2} --card {vn} --no-other-addenda --no-other-retired-cards --network testnet --root-letters B,D --room 16 --root - --root-first-card --seat-map C,H,E --keys @2=KEY --word1 @2=WORD1 --shapes <file> …`, <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @2, filled by the new root's child at E; a room successor takes every shape from <file>, and one left out is dropped{CONSENT_LIT}"
         )],
     );
     lacks(&err(&o), "--replace");
     no_root_prompt(&o);
+    // Fable whole-diff fold J create I-1: RS2 replaced RN, so a run on
+    // RS2's chain without `--card RN` is refused with AT90 first.
     let without_rn = drop_flag(rs2a_args(&rs2, &rn, &[]), "--card", 1);
     let o2 = run_create(&without_rn, &fx_stdin(FX_1));
     exit(&o2, 1);
     stderr_is(
         &o2,
-        &["mr: `--root-letters`: letter B fills no seat of the cards given (their letters: C and H). Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if B is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave B out".to_owned()],
+        &[format!(
+            "mr: card {} replaced card {}, which is not given: give card {} with `--card`, and each addendum of it; `--no-other-retired-cards` says every retired card of this chain is given",
+            rs2.digest, rn.digest, rn.digest
+        )],
     );
     let e = root_with_letters("E");
     let words = printed_create(&o, "supersedes");
@@ -764,7 +774,7 @@ fn fj2_at21_no_seat_for_new_root() {
     stderr_is(
         &o,
         &[format!(
-            "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v2} --card {vn} --no-other-addenda --network testnet --root-letters B,D …`. A new root would make no seed here: a root makes only the creator's and the heirs' seeds"
+            "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v2} --card {vn} --no-other-addenda --no-other-retired-cards --network testnet --root-letters B,D …`. A new root would make no seed here: a root makes only the creator's and the heirs' seeds"
         )],
     );
     lacks(&err(&o), "(2)");
@@ -1099,6 +1109,7 @@ fn fj2_root_letters_every_kit_line() {
             "--card",
             &rn.value(),
             "--no-other-addenda",
+            "--no-other-retired-cards",
             "--root",
             "-",
             "--root-first-card",
diff --git i/crates/mr-cli/tests/fj3_at47.rs w/crates/mr-cli/tests/fj3_at47.rs
index 5d87fd12..8933871d 100644
--- i/crates/mr-cli/tests/fj3_at47.rs
+++ w/crates/mr-cli/tests/fj3_at47.rs
@@ -796,7 +796,7 @@ fn fj3_at47_chain_flags() {
             S_LOAD_LIT.to_owned(),
             s_export(1, 'A', "m/270028'/1'/33'"),
             format!(
-                "{S_RUN_KEYS_LIT}`mr create --supersedes {} --card {} --no-other-addenda --network testnet --replace @1 --keys @1=KEY --word1 @1=WORD1 …`{S_CONSENT_LIT}",
+                "{S_RUN_KEYS_LIT}`mr create --supersedes {} --card {} --no-other-addenda --no-other-retired-cards --network testnet --replace @1 --keys @1=KEY --word1 @1=WORD1 …`{S_CONSENT_LIT}",
                 printed_value(&hn1),
                 printed_value(&hn)
             ),
diff --git i/crates/mr-cli/tests/fjf_create.rs w/crates/mr-cli/tests/fjf_create.rs
new file mode 100644
index 00000000..f1b173b8
--- /dev/null
+++ w/crates/mr-cli/tests/fjf_create.rs
@@ -0,0 +1,219 @@
+//! Fable whole-diff review of fold J, slice `create`, I-1 (plan-owned
+//! erratum): a run on a chain whose live base card is a successor takes
+//! every retired card (spec §5d *What `create` checks, in order*, step 4b;
+//! AT90).
+
+use crate::fj1_common::*;
+
+/// The step 4b usage text for `flag` on live base card `d`.
+fn needs_retired(flag: &str, d: &str) -> String {
+    format!(
+        "mr: `{flag}`: card {d} replaced an earlier card, so this run needs every retired card of its chain with `--card` (each card it replaced, directly or through other successors, and each addendum of those), then `--no-other-retired-cards`: fresh letters and the rounds of new seats are read from every card of the chain"
+    )
+}
+
+/// AT90 for card `d`, whose predecessor `p` is not given.
+fn at90(d: &str, p: &str) -> String {
+    format!(
+        "mr: card {d} replaced card {p}, which is not given: give card {p} with `--card`, and each addendum of it; `--no-other-retired-cards` says every retired card of this chain is given"
+    )
+}
+
+/// AT15's first sentences for letter `l` at seat `@i`, named by card `d`.
+fn at15_head(l: char, i: u8, d: &str) -> String {
+    format!(
+        "mr: seed letter {l} at seat @{i} is already used by card {d} given to this run: a letter is never reused within a chain while its plates are kept. Make a new seed at a free letter. "
+    )
+}
+
+/// RD: a room successor of N keeping @0 and @1 (seat @2, seed F, dropped).
+fn rd(n: &Made) -> Made {
+    let mut v = s(&[
+        "--supersedes",
+        &n.value(),
+        "--no-other-addenda",
+        "--room",
+        "16",
+        "--shapes",
+        &shapes(&["wsh(multi(2,@0,@1))"]),
+        "--keys",
+    ]);
+    v.extend([key('B', 0, 1), key('C', 1, 1)]);
+    v.extend(roles(&["alice=creator:B", "bob=heir:C"]));
+    v.push("--hot-cold-seed".to_owned());
+    let m = create(&v);
+    holds(&m.stdout, "seat @2 (letter F): dropped by this card");
+    m
+}
+
+/// RDA: an addendum of RD adding seat @2 with seed `l` (word 1 and its
+/// round-0 key), `chain` after `--no-other-addenda`.
+fn rda_args(rd: &Made, l: char, chain: &[&str]) -> Vec<String> {
+    let mut v = s(&["--addendum-to", &rd.value(), "--no-other-addenda"]);
+    v.extend(s(chain));
+    v.extend(s(&[
+        "--shapes",
+        &shapes(&["wsh(multi(2,@0,@2))"]),
+        "--word1",
+        &format!("@2={}", word1(l, 2)),
+        "--keys",
+    ]));
+    v.extend([key('B', 0, 1), key(l, 2, 0)]);
+    v.extend(roles(&[
+        "alice=creator:B",
+        "bob=heir:C",
+        &format!("carol=cosigner:{l}"),
+    ]));
+    v
+}
+
+/// RD2: a room successor of RD adding seat @2 with seed F (word 1 and its
+/// round-0 key), `chain` after `--no-other-addenda`.
+fn rd2_args(rd: &Made, chain: &[&str]) -> Vec<String> {
+    let mut v = s(&["--supersedes", &rd.value(), "--no-other-addenda"]);
+    v.extend(s(chain));
+    v.extend(s(&[
+        "--room",
+        "16",
+        "--shapes",
+        &shapes(&["wsh(multi(2,@0,@1))", "wsh(multi(2,@0,@2))"]),
+        "--word1",
+        &format!("@2={}", word1('F', 2)),
+        "--keys",
+    ]));
+    v.extend([key('B', 0, 2), key('C', 1, 2), key('F', 2, 0)]);
+    v.extend(roles(&[
+        "alice=creator:B",
+        "bob=heir:C",
+        "carol=cosigner:F",
+    ]));
+    v.push("--hot-cold-seed".to_owned());
+    v
+}
+
+#[test]
+fn fjf_create_dropped_seat_readded_refused() {
+    let n = n();
+    let rd = rd(&n);
+    // The reviewer's probe: RDA re-adds @2 with F, N not given.
+    let o = create_output(&rda_args(&rd, 'F', &[]));
+    exit(&o, 2);
+    stderr_is(&o, &[needs_retired("--addendum-to", &rd.digest)]);
+    let o = create_output(&rda_args(&rd, 'F', &["--no-other-retired-cards"]));
+    exit(&o, 1);
+    stderr_is(&o, &[at90(&rd.digest, &n.digest)]);
+    lacks(&out(&o), "card digest:");
+    // Run as it says: `--card N` added. F is N's letter: AT15.
+    let o = create_output(&rda_args(
+        &rd,
+        'F',
+        &["--card", &n.value(), "--no-other-retired-cards"],
+    ));
+    exit(&o, 1);
+    holds(&err(&o), &at15_head('F', 2, &n.digest));
+    lacks(&out(&o), "card digest:");
+    // A room successor of RD that adds @2 with F: the same two refusals.
+    let o = create_output(&rd2_args(&rd, &[]));
+    exit(&o, 2);
+    stderr_is(&o, &[needs_retired("--supersedes", &rd.digest)]);
+    let o = create_output(&rd2_args(&rd, &["--no-other-retired-cards"]));
+    exit(&o, 1);
+    stderr_is(&o, &[at90(&rd.digest, &n.digest)]);
+    let o = create_output(&rd2_args(
+        &rd,
+        &["--card", &n.value(), "--no-other-retired-cards"],
+    ));
+    exit(&o, 1);
+    holds(&err(&o), &at15_head('F', 2, &n.digest));
+    lacks(&out(&o), "card digest:");
+    // A fresh seed (G) at the re-added seat, N given: exit 0, and the
+    // re-mint note names `--no-other-retired-cards`.
+    let m = create(&rda_args(
+        &rd,
+        'G',
+        &["--card", &n.value(), "--no-other-retired-cards"],
+    ));
+    assert!(
+        m.notes("alice")
+            .iter()
+            .any(|x| x.contains("`--card` with card ") && x.contains("`--no-other-retired-cards`")),
+        "Alice's notes:\n{}",
+        m.notes("alice").join("\n")
+    );
+}
+
+#[test]
+fn fjf_create_every_predecessor_given() {
+    // N → S (carry-over) → S2 (carry-over of S, N given).
+    let n = n();
+    let s1 = s_(&n);
+    let mut v = s(&[
+        "--supersedes",
+        &s1.value(),
+        "--card",
+        &n.value(),
+        "--no-other-addenda",
+        "--no-other-retired-cards",
+        "--replace",
+        "@2",
+        "--word1",
+        &format!("@2={}", word1('J', 2)),
+        "--keys",
+    ]);
+    v.extend([key('B', 0, 0), key('C', 1, 0), key('J', 2, 2)]);
+    v.extend(roles(&[
+        "alice=creator:B",
+        "bob=heir:C",
+        "carol=cosigner:J",
+    ]));
+    v.push("--hot-cold-seed".to_owned());
+    let s2 = create(&v);
+    let add = |chain: &[&str]| swap(a_args(&s2, chain), "carol=cosigner:F", "carol=cosigner:J");
+    // S given, N not: S2's predecessor is given, S's is not.
+    let o = create_output(&add(&["--card", &s1.value(), "--no-other-retired-cards"]));
+    exit(&o, 1);
+    stderr_is(&o, &[at90(&s1.digest, &n.digest)]);
+    // N given, S not: the chain is broken, so AT12 refuses first (step 3).
+    let o = create_output(&add(&["--card", &n.value(), "--no-other-retired-cards"]));
+    exit(&o, 1);
+    stderr_is(
+        &o,
+        &[format!(
+            "mr: card {} names card {}, which was not given: give every card of this set with `--card`; if you did, it is not a later card of this set: ask the sender",
+            s2.digest, s1.digest
+        )],
+    );
+    // Both given: exit 0.
+    exit(
+        &create_output(&add(&[
+            "--card",
+            &s1.value(),
+            "--card",
+            &n.value(),
+            "--no-other-retired-cards",
+        ])),
+        0,
+    );
+}
+
+#[test]
+fn fjf_create_flag_no_other_retired_cards() {
+    let n = n();
+    // Named in `mr create --help`.
+    holds(
+        &out(&Cmd::new("create").with(&["--help"]).go()),
+        "--no-other-retired-cards",
+    );
+    // Only with `--addendum-to` or `--supersedes`: clap's own text.
+    let o = create_output(&n_args(&["--no-other-retired-cards"]));
+    exit(&o, 2);
+    holds(
+        &err(&o),
+        "the following required arguments were not provided",
+    );
+    // On a chain whose live base card is the first card it changes nothing:
+    // A's command with it gives A's strings.
+    let a = a(&n);
+    let a2 = create(&a_args(&n, &["--no-other-retired-cards"]));
+    assert_eq!(a2.strings, a.strings, "the same card as A");
+}
diff --git i/crates/mr-cli/tests/m12_fold_e45.rs w/crates/mr-cli/tests/m12_fold_e45.rs
index 9e62b5d6..afc036a4 100644
--- i/crates/mr-cli/tests/m12_fold_e45.rs
+++ w/crates/mr-cli/tests/m12_fold_e45.rs
@@ -184,6 +184,11 @@ fn m12_fold_usage_error_closed_list() {
         // of the run's flag test).
         ("create/chainrun.rs", "--supersedes"),
         ("create/chainrun.rs", "--supersedes"),
+        // Step 4b (plan-owned erratum, Fable whole-diff fold J create I-1):
+        // no `--no-other-retired-cards` on a successor chain,
+        // `chain_text::retired_cards_answer_needed`, found by the first
+        // literal after it (step 5's `--supersedes`).
+        ("create/chainrun.rs", "--supersedes"),
         // Fold J slice J1 (spec §5d *What `create` checks, in order*, step
         // 7; plan D12): a successor's six usage texts, `chain_text`'s (a
         // carry-over's shape or field flag, a room successor's template, a
diff --git i/crates/mr-codec/src/chain_text.rs w/crates/mr-codec/src/chain_text.rs
index 2af3d565..e8b6e677 100644
--- i/crates/mr-codec/src/chain_text.rs
+++ w/crates/mr-codec/src/chain_text.rs
@@ -299,7 +299,7 @@ impl ChainFlag {
 /// the retired card's digest, \<d'\> the live base card's.
 pub fn at6_create_retired(flag: ChainFlag, d: &str, d_live: &str) -> String {
     format!(
-        "card {d} is retired: successor {d_live} replaces it; give `{}` the live card {d_live}, and {d} with `--card`",
+        "card {d} is retired: successor {d_live} replaces it; give `{}` the live card {d_live}, and {d} with `--card`, then `--no-other-retired-cards` once every retired card of its chain is given with `--card`",
         flag.flag()
     )
 }
@@ -332,6 +332,25 @@ pub fn no_other_addenda_with_addendum(d_addendum: &str, d: &str) -> String {
     )
 }
 
+/// Step 4b's first text (spec §5d *What `create` checks*, step 4b;
+/// plan-owned erratum, Fable whole-diff fold J create I-1), usage: card
+/// <d>, the live base card, is a successor and no `--no-other-retired-cards`.
+pub fn retired_cards_answer_needed(flag: ChainFlag, d: &str) -> String {
+    format!(
+        "`{}`: card {d} replaced an earlier card, so this run needs every retired card of its chain with `--card` (each card it replaced, directly or through other successors, and each addendum of those), then `--no-other-retired-cards`: fresh letters and the rounds of new seats are read from every card of the chain",
+        flag.flag()
+    )
+}
+
+/// AT90 (spec §5d *What `create` checks*, step 4b; plan-owned erratum,
+/// Fable whole-diff fold J create I-1): card <d> names card <p> as its
+/// predecessor and no card given is <p>.
+pub fn at90(d: &str, p: &str) -> String {
+    format!(
+        "card {d} replaced card {p}, which is not given: give card {p} with `--card`, and each addendum of it; `--no-other-retired-cards` says every retired card of this chain is given"
+    )
+}
+
 /// AT16's list form (spec §5d L21404-21409): every fresh letter,
 /// ascending, each with its BIP-39 English word range.
 pub fn at16_list(fresh: &[u8]) -> String {
@@ -1447,6 +1466,10 @@ pub struct ChainCmdHead {
     /// \<chain flags\>' `--no-other-addenda`: true when none of
     /// `other_cards` is an addendum of the live base card.
     pub no_other_addenda: bool,
+    /// \<chain flags\>' `--no-other-retired-cards`: true when the live base
+    /// card is a successor (plan-owned erratum, Fable whole-diff fold J
+    /// create I-1).
+    pub no_other_retired_cards: bool,
     /// The run's network: `--network <net>` prints when it is not main.
     pub network: Network,
     /// Part 1b: the run's `--root-letters`, when given (any order; printed
@@ -1467,6 +1490,9 @@ impl ChainCmdHead {
         if self.no_other_addenda {
             v.push("--no-other-addenda".to_owned());
         }
+        if self.no_other_retired_cards {
+            v.push("--no-other-retired-cards".to_owned());
+        }
         if self.network != Network::Main {
             v.push(format!("--network {}", self.network));
         }
diff --git i/crates/mr-codec/src/fold_j_pages.in w/crates/mr-codec/src/fold_j_pages.in
index f377e27a..772c096b 100644
--- i/crates/mr-codec/src/fold_j_pages.in
+++ w/crates/mr-codec/src/fold_j_pages.in
@@ -83,7 +83,8 @@ engrave its ms1 plate. 2. Export the new seed's key at the seat's
 path: run `mr create --addendum-to` without it, and it prints the
 path. 3. Run `mr create --addendum-to` with every other card of this
 set as `--card`, and `--no-other-addenda` when none of them is an
-addendum of the live card, the new
+addendum of the live card, `--no-other-retired-cards` when the live
+card replaced an earlier card, the new
 person in a role and, if a root made any seed of this set,
 `--root-letters` with the letters from every line "root … made
 letters …" in the kit notes of this set's cards (the first card's,
diff --git i/crates/mr-codec/src/kits.rs w/crates/mr-codec/src/kits.rs
index 3dfb1c47..66840908 100644
--- i/crates/mr-codec/src/kits.rs
+++ w/crates/mr-codec/src/kits.rs
@@ -980,6 +980,8 @@ pub struct RemintChain {
     pub cards: Vec<String>,
     /// `--no-other-addenda` was given.
     pub no_other_addenda: bool,
+    /// `--no-other-retired-cards` was given.
+    pub no_other_retired_cards: bool,
     /// `--room` as given: `Some` exactly on a room successor.
     pub room: Option<u16>,
     /// The `--replace` seats, ascending.
@@ -4022,6 +4024,9 @@ fn remint_note(card: &KitCard, sheet: &[String], hot_path_needed: bool) -> Strin
         if ch.no_other_addenda {
             have.push("`--no-other-addenda`".to_owned());
         }
+        if ch.no_other_retired_cards {
+            have.push("`--no-other-retired-cards`".to_owned());
+        }
         if let Some(r) = ch.room {
             have.push(format!("`--room {r}`"));
         }
diff --git i/design/SPEC_refugium_mr1.md w/design/SPEC_refugium_mr1.md
index 71abd684..9b8b4011 100644
--- i/design/SPEC_refugium_mr1.md
+++ w/design/SPEC_refugium_mr1.md
@@ -21131,9 +21131,13 @@ I-3).
   a `--supersedes` or `--addendum-to` card that is retired (a card given
   to the run with `--card` or `--sibling` names it as its
   predecessor): "card <d> is retired: successor <d'> replaces it; give
-  `--supersedes` the live card <d'>, and <d> with `--card`" (with
-  `--addendum-to`: "card <d> is retired: successor <d'> replaces it; give
-  `--addendum-to` the live card <d'>, and <d> with `--card`"); and one
+  `--supersedes` the live card <d'>, and <d> with `--card`, then
+  `--no-other-retired-cards` once every retired card of its chain is
+  given with `--card`" (with `--addendum-to`: "card <d> is retired:
+  successor <d'> replaces it; give `--addendum-to` the live card <d'>,
+  and <d> with `--card`, then `--no-other-retired-cards` once every
+  retired card of its chain is given with `--card`"; the clause after
+  "with `--card`" is a plan-owned erratum, Fable whole-diff fold J create I-1, step 4b); and one
   that is an addendum: "card <d> is an addendum of set <parent set id>:
   a successor replaces the base card; give `--supersedes` that set's
   live card, and this card with `--card`" (with `--addendum-to`: "card
@@ -21503,7 +21507,9 @@ J-B5, J-C5).
 M-4, S-2; review r6 M-1).
 - A letter is **fresh** in a `create` run when no card given to the run
   (with `--addendum-to`, `--supersedes`, `--card` or `--sibling`) names
-  it, in a seat map or a bundle-list entry. Kits keep the whole chain
+  it, in a seat map or a bundle-list entry; on a chain whose live base
+  card is a successor the cards given hold every retired card (step 4b
+  of *What `create` checks*, plan-owned erratum, Fable whole-diff fold J create I-1). Kits keep the whole chain
   (R-Q5), so a retired seed's plates are still there, and a fresh letter
   keeps every plate unambiguous (R-Q10). A seed replacement's new
   letter, the letter of a seat an addendum or a room successor adds, and
@@ -21567,7 +21573,9 @@ stands only for what "What "…" stands for" lists.
     <chain flags> is `--card` with each other card the run was given,
     retired cards included, then `--no-other-addenda` when none of them
     is an addendum of the live base card (review r1 I-3: step 4 of
-    *What `create` checks* requires it then). When the cards given do not name one live base card, the row
+    *What `create` checks* requires it then), then
+    `--no-other-retired-cards` when the live base card is a successor
+    (plan-owned erratum, Fable whole-diff fold J create I-1: step 4b requires it then). When the cards given do not name one live base card, the row
     prints no command; it prints AT12's not-linked text or AT7 in its
     place.
   - **<R>, the replaced seats**, given by the row that prints the
@@ -22004,6 +22012,28 @@ each step refuses, exit 1 unless marked usage, before the next runs):
    base card given is refused, usage, exit 2: "`--no-other-addenda`: card
    <d'> given with `--card` is an addendum of card <d>: drop
    `--no-other-addenda`".
+4b. The retired cards (plan-owned erratum, Fable whole-diff fold J
+   create I-1), when the live base card is a successor (the cards it
+   replaced, directly or through other successors, and each addendum of those are retired, and *Fresh
+   letters* and *Changed seats and rounds* read them): without
+   `--no-other-retired-cards`, usage, exit 2: "`<flag>`: card <d>
+   replaced an earlier card, so this run needs every retired card of its
+   chain with `--card` (each card it replaced, directly or through other
+   successors, and each addendum of those), then
+   `--no-other-retired-cards`: fresh letters and the rounds of new seats
+   are read from every card of the chain"; then, from the live base card
+   along each predecessor link, the first card whose predecessor no card
+   given is, exit 1 (**AT90**): "card <d> replaced card <p>, which is not
+   given: give card <p> with `--card`, and each addendum of it;
+   `--no-other-retired-cards` says every retired card of this chain is
+   given", <p> the predecessor digest that card names. (A card in the
+   middle of the chain left out is AT12's, step 3. A retired addendum
+   left out cannot be seen: `--no-other-retired-cards` attests it.) On a
+   chain whose live base card is the first card, `--no-other-retired-cards`
+   is taken and changes nothing. Without this step a dropped seat (*Dropping
+   a seat*) re-added by an addendum or a room successor took round 0 and
+   any letter when the retired card was left out, so the same seed gave the
+   retired card's key again: one key on two policies of one chain.
 5. The contiguity check (AT74, by run as above).
 6. The chain-wide checks on the cards given.
 7. `--addendum-to` only: its `--shapes` file read as today, σ_base
@@ -22804,7 +22834,8 @@ wrapped by `scripts/fold-i-clean-procedures.py`).
   path: run `mr create --addendum-to` without it, and it prints the
   path. 3. Run `mr create --addendum-to` with every other card of this
   set as `--card`, and `--no-other-addenda` when none of them is an
-  addendum of the live card, the new
+  addendum of the live card, `--no-other-retired-cards` when the live
+  card replaced an earlier card, the new
   person in a role and, if a root made any seed of this set,
   `--root-letters` with the letters from every line \"root … made
   letters …\" in the kit notes of this set's cards (the first card's,
@@ -23687,7 +23718,8 @@ AT46's destroyed form, AT51) the same words. <ids> are display ids, as
   was given (the live base card's strings; `--card` with each other card
   given, the positional card included when it is not the live base card,
   in the order given; then `--no-other-addenda` when none of them is an
-  addendum of the live base card).
+  addendum of the live base card; then `--no-other-retired-cards` when
+  the live base card is a successor, plan-owned erratum, Fable whole-diff fold J create I-1).
 - **Letters** (design note §2.1 Letters): each seat of <R> but `@<h>`,
   ascending, takes the lowest letter that no card given to this run,
   `--sibling` cards included (J3-PLAN-OPEN Q7), names (in a seat map or
@@ -26600,7 +26632,8 @@ Under that ruling, the build's bounds and mechanisms are adopted as
   [--compromised <set-id> …]]
   [--shapes <file>] [--room <n>] [--root - … --root-first-card [--root-label-set-id]]
   [(--addendum-to <mr1> | --supersedes <mr1> [--replace @<i> …])
-  [--card <mr1> …] [--no-other-addenda] [--root-letters <L,…>]]
+  [--card <mr1> …] [--no-other-addenda] [--no-other-retired-cards]
+  [--root-letters <L,…>]]
   [--hot-cold-seed] [--heir-holds-hot-path]`
   — `<seeds>` is a comma list of letters, `letter#fingerprint` for a
   letter two seats' seeds share (`upgrade` only, §5c, r21 I2), and `hot`
@@ -26653,7 +26686,11 @@ Under that ruling, the build's bounds and mechanisms are adopted as
   value, a chunked card's strings in one value separated by spaces)
   gives the chain's other cards, each addendum of the live base card
   and any retired card; `--no-other-addenda` attests that the live base
-  card has no addendum (required when no `--card` is an addendum of it).
+  card has no addendum (required when no `--card` is an addendum of it);
+  `--no-other-retired-cards` attests that every retired card of the
+  chain is given with `--card` (required when the live base card is a
+  successor: §5d step 4b, AT90; plan-owned erratum, Fable whole-diff
+  fold J create I-1).
   Every rule, text and check order of these runs is §5d's; they print
   no address (AT4 in its place), AT5, the order of an addition or of a
   successor, AT8, AT9 and AT14, AT76, AT77 and AT89's dropped lines.
diff --git i/design/TRACE_mr_v0_1.md w/design/TRACE_mr_v0_1.md
index a5949047..c4136bca 100644
--- i/design/TRACE_mr_v0_1.md
+++ w/design/TRACE_mr_v0_1.md
@@ -6283,7 +6283,7 @@ canonical rule 1), and every golden output Build impact (18) lists.
 | §5d | L19875 | "`create --addendum-to` writes the parent's horizon (none when the parent has none) and the parent's S_total" | (codec read of A's header) A's horizon field equals N's and its S_total is 18; NT (`fj1_common::nt()`: N's command with block 0 given `epochs`, `delta-blocks 52560` and `anchor-height 1000000`, `--horizon 20` and `--bundle-account B:84:0`; N's blocks have no epoch axis, which `--horizon` needs on a first card), then A's command with `--addendum-to NT` in place of `--addendum-to N`, A's block unchanged (no epoch axis: an addendum's horizon is its set's, owner ruling 2026-10-15, J1 plan Q3): exit 0, that addendum's horizon 20, and `mr decode` of its strings with `--network testnet`: exit 0, stdout holds "horizon: 20 years"; A's command with `--horizon 20`, and with `--room 4`: exit 2, clap's conflict text | A | FJ1 | fj1_add_horizon_and_s_total | |
 | §5d | L20877 | "needs every addendum of card <d> with `--card`, or `--no-other-addenda` when it has none" | A's command without `--no-other-addenda`: exit 2, "mr: `--addendum-to` needs every addendum of card <dN> with `--card`, or `--no-other-addenda` when it has none"; run as it says (with `--no-other-addenda`): exit 0 | P | FJ1 | fj1_add_addenda_answer_then_runs | |
 | §5d | L20881 | "given with `--card` is an addendum of card <d>: drop `--no-other-addenda`" | A2's command with `--no-other-addenda` too: exit 2, "mr: `--no-other-addenda`: card <dA> given with `--card` is an addendum of card <dN>: drop `--no-other-addenda`" | P | FJ1 | fj1_add_no_other_addenda_with_addendum_refused | |
-| §5d | L20300 | "give `--addendum-to` the live card <d'>, and <d> with `--card`" | `mr create … --addendum-to N --card S …` (A's other flags): exit 1, "mr: card <dN> is retired: successor <dS> replaces it; give `--addendum-to` the live card <dS>, and <dN> with `--card`"; run as it says (`--addendum-to S --card N`, A's other flags with `--role carol=cosigner:H` in place of `--role carol=cosigner:F`, since F is on no seat of an addendum of S): exit 0 (an addendum of S); (whole-diff r1 d I-4) the refusal line is compared with the spec text as a literal: "mr: card <dN> is retired: successor <dS> replaces it; give `--addendum-to` the live card <dS>, and <dN> with `--card`" | P | FJ1 | fj1_add_parent_retired_then_runs | |
+| §5d | L20300 | "give `--addendum-to` the live card <d'>, and <d> with `--card`" | `mr create … --addendum-to N --card S …` (A's other flags): exit 1, "mr: card <dN> is retired: successor <dS> replaces it; give `--addendum-to` the live card <dS>, and <dN> with `--card`, then `--no-other-retired-cards` once every retired card of its chain is given with `--card`"; run as it says (`--addendum-to S --card N --no-other-retired-cards`, A's other flags with `--role carol=cosigner:H` in place of `--role carol=cosigner:F`, since F is on no seat of an addendum of S): exit 0 (an addendum of S); (whole-diff r1 d I-4) the refusal line is compared with the spec text as a literal: "mr: card <dN> is retired: successor <dS> replaces it; give `--addendum-to` the live card <dS>, and <dN> with `--card`, then `--no-other-retired-cards` once every retired card of its chain is given with `--card`" (Fable whole-diff fold J create I-1) | P | FJ1 | fj1_add_parent_retired_then_runs | |
 | §5d | L20305 | "an addendum names the base card; give `--addendum-to` that set's live card, and this card with `--card`" | `--addendum-to A --card N`: exit 1, "mr: card <dA> is an addendum of set <idN>: an addendum names the base card; give `--addendum-to` that set's live card, and this card with `--card`"; run as it says (`--addendum-to N --card A`): exit 0 | P | FJ1 | fj1_add_parent_is_addendum_then_runs | |
 | §5d | L20923 | "no room for this addendum: its shapes need <n> slots and this set has <r> left." | N made with `--room 1`, then A's command with two blocks: exit 1, exactly "mr: no room for this addendum: its shapes need 2 slots and this set has 1 left." | P | FJ1 | fj1_add_no_room_refused | |
 | §5d | L20924 | "no room for this addendum: this set's chain has 8 shapes, the most one chain holds." | a chain of 8 shapes (N with six addenda of one shape each), a seventh addendum: exit 1, exactly this text | P | FJ1 | fj1_add_eight_shapes_refused | |
@@ -6315,14 +6315,14 @@ canonical rule 1), and every golden output Build impact (18) lists.
 | §5d | L19901 | "a seat no shape of the card uses is not a seat of the check" | (review r1 I-6) each `--seat-check <idA>:@<i>=sc:<x>` value A's kit sheets print equals the seat-check value `mr verify A --network testnet --card N --keys <N's @0, @1 and @2 plates> <G's @3 plate>` (N's @1 and @2 plates fill seats no shape of A uses, which nothing requires there, *Its unused parent seats need no key*) prints for that seat: A's @0 and @3 values, each computed over seats @0 and @3 alone (seats @1 and @2, in no shape of A, are not seats of the check), and that run prints no "no seat check printed" line; the same run given those values: exit 0; `mr member A --network testnet --card N --epoch 0 --slot 0 --for-spend --keys <B's @0 plate of N> <G's @3 plate>` (keys for the seats A's shapes use alone) and those values + tip: exit 0 | A | FJ1 | fj1_add_seat_check_wallet_half | |
 | §5d | L20375 | "`create --addendum-to` and `create --supersedes` run the same checks over the chain with the new card in it" | A's command with `@0=B0r1` (seat @0's key at round 1, where N has round 0): exit 1, today's path refusal naming m/270028'/1'/0'; and (codec) `Chain::read` given a hand-built new card with N that breaks each of the chain checks 1 to 7 refuses with that check's text, the new card named by its digest; (J1 plan Q5) A's command with `@1=C1r0` added to `--keys` (seat @1 is in no shape of A): exit 1, stderr exactly "mr: `--keys @1`: seat @1 is in no shape of this addendum, so it takes no key there: drop `@1=` from `--keys`, or use seat @1 in a shape of the `--shapes` file"; run as it says (A's command as written): exit 0; (whole-diff r1 c I-1, step 10) `--addendum-to N --no-other-addenda --shapes <file of wsh(multi(2,@0,@1,@2))> --keys B0r0 C1r0 F2r0` + N's roles: exit 1, stderr holds a line starting "mr: shape 0 of card <dN> and shape 0 of card " and ending " are the same shape: a chain holds each shape once"; `--addendum-to HN --no-other-addenda --shapes <file of wsh(or_d(pk(@0),pk(@2)))> --keys B0r0 @2=<X0 record at seat 2, round 0>` + HN's roles: exit 1, stderr holds a line starting "mr: seat @2, the hot seat, is in shape 1 of card <dHN> and in shape 0 of card " and ending ": the hot seat is in one shape of a chain" | P | FJ1 | fj1_add_chain_checks_on_new_card | |
 | §5d | L20508 | "`create`'s closing checklist ends §5c's seat-check `mr verify` command, after `--keys \"KEY_1\" \"KEY_2\"`, with `<chain cards>`" | (whole-diff r1 O1; run what you print) A's run: stdout holds the closing checklist's line "before the first deposit, compare the seat check of every seat a plate fills …" whose `mr verify` command ends `--card <N's strings>`; with MR1_CARD A's strings, SEEDS B's words, KEY_1 the C and F plates of N and KEY_2 the G plate of A: exit 0 | O | FJ1 | fj1_create_checklist_verify_runs | |
-| §5d | L19997 | "and an addendum on its parent chain's keys" | A's run with `--sibling N` in place of `--no-other-cards-on-these-paths`: exit 0, no collision (N is the `--addendum-to` card); (whole-diff r2 I-1; run what you print) with `--sibling Y` in its place, Y a set made by `create` with `--shapes <N.shapes> --seat-map B,L,M --keys B0r0 L1r0 M2r0`, roles alice=creator:B, bob=heir:L, carol=cosigner:M and `--hot-cold-seed` (a parent card's seat): exit 1, stderr holds the line "mr: this card's seat @0 collides with set <idY>'s seat @0 (the same master fingerprint at the same origin path): one key on two cards; an addendum cannot change a seat's round: for a seat of the parent card, give it a new round on a successor of the live card (`mr create --supersedes <live card> --replace @0`, §5d), then make this addendum on that successor"; the same with `--round @0=1` added, and with `--replace @0` added: exit 2, clap's conflict text; the remedy as printed, `--supersedes N --no-other-addenda --replace @0 --word1 @0=<B word 1> --keys B0r1 C1r0 F2r0` (roles as N, `--hot-cold-seed`) making S0, then A's command on S0 with `--sibling Y` and `@0=B0r1`: exit 0; with `--sibling Y2`, Y2 a set made with `--shapes <file of wsh(multi(2,@0,@1,@2,@3))> --seat-map K,L,M,H --accept-typed-letter @3 --keys K0r0 L1r0 M2r0 G3r0`, roles alice=creator:K, bob=heir:L, carol=cosigner:M, dan=cosigner:H and `--hot-cold-seed` (a new seat, A's second used seat): exit 1, stderr holds the line "mr: this card's seat @3 collides with set <idY2>'s seat @3 (the same master fingerprint at the same origin path): one key on two cards; an addendum cannot change a seat's round: for a new seat, give it another seed (`--word1 @3=WORD1`), or, for a move, every seat's (§4)", the card seat @3 and not "seat @1"; the remedy as printed, A's command with seed I in place of seed G for seat @3 (`--word1 @3=<I word 1>`, `@3=I3r0`, `dan=cosigner:I`): exit 0; (whole-diff r3 I-1; run what you print) A2's command (`--addendum-to N --card A`, used seats @1 and @3) with `--sibling Y4`, Y4 a set made with `--shapes <N.shapes> --seat-map K,C,M --accept-typed-letter @1 --keys K0r0 L1r0 M2r0`, roles alice=creator:K, bob=heir:C, carol=cosigner:M and `--hot-cold-seed` (its seat @1 is letter C on another seed): exit 0, stderr holds the line "warning: the seed of seat @1 has letter C, as set <idY4>'s seat @1, which is another seed: while that set's plates stay in the kits (§4), an heir holds two seeds of letter C; choose another letter unless the old seed's plates are gone" and the kit sheet holds the same text without "warning: ", the card seat @1 and not "the seed of seat @0" | A | FJ1 | fj1_add_sibling_exemption | |
+| §5d | L19997 | "and an addendum on its parent chain's keys" | A's run with `--sibling N` in place of `--no-other-cards-on-these-paths`: exit 0, no collision (N is the `--addendum-to` card); (whole-diff r2 I-1; run what you print) with `--sibling Y` in its place, Y a set made by `create` with `--shapes <N.shapes> --seat-map B,L,M --keys B0r0 L1r0 M2r0`, roles alice=creator:B, bob=heir:L, carol=cosigner:M and `--hot-cold-seed` (a parent card's seat): exit 1, stderr holds the line "mr: this card's seat @0 collides with set <idY>'s seat @0 (the same master fingerprint at the same origin path): one key on two cards; an addendum cannot change a seat's round: for a seat of the parent card, give it a new round on a successor of the live card (`mr create --supersedes <live card> --replace @0`, §5d), then make this addendum on that successor"; the same with `--round @0=1` added, and with `--replace @0` added: exit 2, clap's conflict text; the remedy as printed, `--supersedes N --no-other-addenda --replace @0 --word1 @0=<B word 1> --keys B0r1 C1r0 F2r0` (roles as N, `--hot-cold-seed`) making S0, then A's command on S0 with `--card N --no-other-retired-cards` (Fable whole-diff fold J create I-1), `--sibling Y` and `@0=B0r1`: exit 0; with `--sibling Y2`, Y2 a set made with `--shapes <file of wsh(multi(2,@0,@1,@2,@3))> --seat-map K,L,M,H --accept-typed-letter @3 --keys K0r0 L1r0 M2r0 G3r0`, roles alice=creator:K, bob=heir:L, carol=cosigner:M, dan=cosigner:H and `--hot-cold-seed` (a new seat, A's second used seat): exit 1, stderr holds the line "mr: this card's seat @3 collides with set <idY2>'s seat @3 (the same master fingerprint at the same origin path): one key on two cards; an addendum cannot change a seat's round: for a new seat, give it another seed (`--word1 @3=WORD1`), or, for a move, every seat's (§4)", the card seat @3 and not "seat @1"; the remedy as printed, A's command with seed I in place of seed G for seat @3 (`--word1 @3=<I word 1>`, `@3=I3r0`, `dan=cosigner:I`): exit 0; (whole-diff r3 I-1; run what you print) A2's command (`--addendum-to N --card A`, used seats @1 and @3) with `--sibling Y4`, Y4 a set made with `--shapes <N.shapes> --seat-map K,C,M --accept-typed-letter @1 --keys K0r0 L1r0 M2r0`, roles alice=creator:K, bob=heir:C, carol=cosigner:M and `--hot-cold-seed` (its seat @1 is letter C on another seed): exit 0, stderr holds the line "warning: the seed of seat @1 has letter C, as set <idY4>'s seat @1, which is another seed: while that set's plates stay in the kits (§4), an heir holds two seeds of letter C; choose another letter unless the old seed's plates are gone" and the kit sheet holds the same text without "warning: ", the card seat @1 and not "the seed of seat @0" | A | FJ1 | fj1_add_sibling_exemption | |
 | §5d | L19863 | "its shapes are the chain's shapes, listed in σ order" | S: K 2, S_total 18, shape 0 and 1 N's templates, seat map B, C, H, rounds @2 = 1, link pred_digest <dN>, pred_set_id <idN>; SA: K 3, its shape 2 A's shape 0 at σ 2, seat map B, C, H, G; SA's command with `--card A` given twice: exit 0, SA's strings (J1 build addendum U8: a card given twice counts once, R6, so its shapes are carried once); (whole-diff r1 d I-2) each shape k of S against N's shape k: `evaluator().axis()`, `table()`, `own_wallet()`, `seats()` and `evaluator().walk().units` equal, and `header.s_total()` equal; NR (N's command with block 1 given `slots <rows file `keep off`>`): stdout holds "slot table (the `--slots` rows file): 2 slots"; SR (S's command on NR): stdout holds "slot table (preset none): 1 slot" and "slot table (the carried shape's rows): 2 slots", no "the `--slots` rows file", and SR's shape 1 `table()` equals NR's, a `SlotTable::Rows`; NW (NR with block 1 also `own-wallet 1`): `own_wallet()` is `Some` and non-empty, and SW (S's command on NW) shape 1 `own_wallet()` equals it | A | FJ1 | fj1_succ_carry_over_makes_successor | |
 | §5d | L19992 | "letter <L'> replaces <L>, round <r>: a new seed (seed replacement)" | S's run: stdout "seat @2: letter H replaces F, round 1: a new seed (seed replacement)" | O | FJ1 | fj1_succ_at77_seed_replacement | |
 | §5d | L19991 | "kept, round <r>: a new key from the same seed (privacy replacement)" | `--supersedes N --no-other-addenda --replace @2 --word1 @2=F1 --keys … @2=F2r1`: "seat @2: letter F kept, round 1: a new key from the same seed (privacy replacement)", exit 0; (whole-diff r1 a I-1) stdout holds "shape 0 (id <idSP0>): replaces shape 0 of card <dN>: sweep its funds" and "shape 1 (id <idSP1>): carried over, same addresses as card <dN>", and no "shape 0 (id <idSP0>): carried over"; `mr decode <SP> --network testnet --card N`: exit 0, the same | O | FJ1 | fj1_succ_at77_privacy_replacement | |
 | §5d | L19982 | "a privacy replacement whose key's master fingerprint differs from the seat's old one is a new seed at a used letter, refused with AT15" | the privacy command with `@2=` a record of another seed of letter F (`own_seed('F', 9, "")`) at round 1: exit 1, AT15's first form "seed letter F at seat @2 is already used by card <dN> given to this run: …" and AT16's list | P | FJ1 | fj1_succ_privacy_fingerprint_refused | |
 | §5d | L19973 | "name the seed seat @<i> takes: for a new seed" | S's command without `--word1 @2=H1` and without `@2=`: stderr "seat @2: export its key at m/270028'/1'/34'" (AT76's no-letter form: @2's key is missing and nothing names its letter), then exit 1 "mr: `--replace @2`: name the seed seat @2 takes: for a new seed, `--word1 @2=WORD1` with its first word, or the seed in `--seeds`; for the same seed at a new round (a privacy change only, never after a loss, theft or departure), `--word1 @2=WORD1` with that seed's own first word"; run as it says (`--word1 @2=H1`, `@2=H2r1`): exit 0 | P | FJ1 | fj1_succ_at88_then_runs | |
 | §5d | L20719 | "export its key at <path>" | S's command with `@2=H2r0` (round 0): stderr "seat @2 (letter H): export its key at m/270028'/1'/34'", then today's path refusal naming m/270028'/1'/34'; run with `@2=H2r1` (exported there): exit 0 | P | FJ1 | fj1_succ_at76_then_runs | |
-| §5d | L19958 | "sets each changed seat's round to 1 + the highest round that seat (by card seat number)" | a successor of S, `--supersedes S --card N --no-other-addenda --replace @2 --word1 @2=J1 --keys @0=B0r0 @1=C1r0 @2=J2r2 --role alice=creator:B --role bob=heir:C --role carol=cosigner:J` (the <chain flags> of review r1 I-3: N is no addendum of S): exit 0, @2's round 2 (S has 1); a room successor of R, `--supersedes R --card N --no-other-addenda --room 16 --shapes N.shapes --keys @0=B0r2 @1=C1r2 @2=F2r2` (roles as N): exit 0, every seat round 2; each without `--no-other-addenda`: exit 2, "mr: `--supersedes` needs every addendum of card <dS> with `--card`, or `--no-other-addenda` when it has none" (<dR> for the second) | A | FJ1 | fj1_succ_rounds_computed | |
+| §5d | L19958 | "sets each changed seat's round to 1 + the highest round that seat (by card seat number)" | a successor of S, `--supersedes S --card N --no-other-addenda --no-other-retired-cards --replace @2 --word1 @2=J1 --keys @0=B0r0 @1=C1r0 @2=J2r2 --role alice=creator:B --role bob=heir:C --role carol=cosigner:J` (the <chain flags> of review r1 I-3: N is no addendum of S): exit 0, @2's round 2 (S has 1); a room successor of R, `--supersedes R --card N --no-other-addenda --no-other-retired-cards --room 16 --shapes N.shapes --keys @0=B0r2 @1=C1r2 @2=F2r2` (roles as N): exit 0, every seat round 2 (`--no-other-retired-cards` on each (Fable whole-diff fold J create I-1)); each without `--no-other-addenda`: exit 2, "mr: `--supersedes` needs every addendum of card <dS> with `--card`, or `--no-other-addenda` when it has none" (<dR> for the second) | A | FJ1 | fj1_succ_rounds_computed | |
 | §5d | L19962 | "`--round` is not taken with `--supersedes` or with `--addendum-to`" | S's command with `--round 1`, and with `--round @2=1`: exit 2, clap's conflict text | P | FJ1 | fj1_succ_round_usage | |
 | §5d | L19987 | "seat @<i> is on no card of this chain" | S's command with `--replace @5`: exit 2, "mr: `--replace @5`: seat @5 is on no card of this chain"; with `--replace @2 --replace @2`: exit 2, "mr: `--replace @2` is given twice" | P | FJ1 | fj1_succ_replace_usage | |
 | §5d | L19929 | "`--supersedes` without `--room` replaces seats: give `--replace @<i>`" | S's command without `--replace`, `--word1` and `@2=H2r1` (`@2=F2r0`), with N's roles (`--role carol=cosigner:F` for `--role carol=cosigner:H`): exit 2, "mr: `--supersedes` without `--room` replaces seats: give `--replace @<i>` for each seat to replace, or `--room 16 --shapes <file>` for a room successor (a full move; <file> every shape you keep, in card seats, keys at the new round's paths)"; the `--replace` remedy: S's command: exit 0; the room remedy run as printed (J1 build addendum U1): the refused command with `--room 16 --shapes` N's shapes file added and every seat's key at round 1's path (`@0=B0r1 @1=C1r1 @2=F2r1`): exit 0, its strings equal R's (the same inputs as R's command) | P | FJ1 | fj1_succ_no_replace_refused | |
@@ -6338,7 +6338,7 @@ canonical rule 1), and every golden output Build impact (18) lists.
 | §5d | L19949 | "this key's fingerprint <fp> is not seed <L>'s (<fp'>), which seat @<i> keeps" | R's command with `@1=` another seed of letter C (`own_seed('C', 9, "")`) at round 1: exit 1, "mr: seat @1: this key's fingerprint <fp> is not seed C's (<fpC>), which seat @1 keeps: export it from seed C's signer, or give `--replace @1`"; run with `@1=C1r1` (seed C's own record there): exit 0 | P | FJ1 | fj1_succ_room_kept_fingerprint_refused | |
 | §5d | L20326 | "without its last clause (\"; a room successor … moves both\"" | a room successor of N given `--card A --card AX` (its <file> N's blocks, A's and AX's): exit 0, stderr "warning: σ_base 2 of card <dAX> is not the chain's next slot 3: its slots overlap card <dA>'s: two addenda were each made without the other; keep both cards, since either may hold funds" and nothing after "funds"; the carry-over with the same cards: exit 1 with the full text; (whole-diff r1 d I-4) the room successor's warning is "warning: σ_base 2 of card <dAX> is not the chain's next slot 3: its slots overlap card <dA>'s: two addenda were each made without the other; keep both cards, since either may hold funds" (no remedy clause), and the carry-over's refusal the same after "mr: " with "; a room successor (`--supersedes … --room`) given every card moves both" appended, both as literals | W | FJ1 | fj1_succ_contiguity_by_kind | |
 | §5d | L20330 | "a room successor cannot absorb both: start a new seed set" | AY: `--addendum-to N --no-other-addenda --shapes AY.shapes --word1 @3=K1 --keys @1=C1r0 @3=K3r0` (roles as A with K for G), `AY.shapes` one block `template wsh(multi(2,@1,@3))`: σ_base 2, n_new 1 (made without A, it adds @3 too); a room successor of N given `--card A --card AY`: exit 1, "mr: card <dAY>'s new seats start at @3, but this chain's next seat is @4; a room successor cannot absorb both: start a new seed set, giving every card of this set as `--sibling`" | P | FJ1 | fj1_succ_overlap_with_new_seats_refused | |
-| §5d | L20298 | "give `--supersedes` the live card <d'>, and <d> with `--card`" | `--supersedes N --card S …`: exit 1, "mr: card <dN> is retired: successor <dS> replaces it; give `--supersedes` the live card <dS>, and <dN> with `--card`"; `--supersedes A --card N`: exit 1, "mr: card <dA> is an addendum of set <idN>: a successor replaces the base card; give `--supersedes` that set's live card, and this card with `--card`"; each run as it says: exit 0 | P | FJ1 | fj1_succ_retired_or_addendum_then_runs | |
+| §5d | L20298 | "give `--supersedes` the live card <d'>, and <d> with `--card`" | `--supersedes N --card S …`: exit 1, "mr: card <dN> is retired: successor <dS> replaces it; give `--supersedes` the live card <dS>, and <dN> with `--card`, then `--no-other-retired-cards` once every retired card of its chain is given with `--card`"; `--supersedes A --card N`: exit 1, "mr: card <dA> is an addendum of set <idN>: a successor replaces the base card; give `--supersedes` that set's live card, and this card with `--card`"; each run as it says (the successor of S with `--card N --no-other-retired-cards`, (Fable whole-diff fold J create I-1)): exit 0 | P | FJ1 | fj1_succ_retired_or_addendum_then_runs | |
 | §5d | L20397 | "shape <k> (id <id>): replaces shape <j> of card <d>: sweep its funds" | S's run: stdout holds AT9 for shape 0 and AT8 for shape 1, as `fj1_decode_report_carried_and_swept` | O | FJ1 | fj1_succ_report_at8_at9 | |
 | §5d | L20764 | "old set <old set id>, replaced by <d>: take no address from it" | S's run: stdout holds the five lines of the order of a successor exactly (<dS>, <idS>, <idN> filled), in place of the order of a move, then "old set <idN>, replaced by <dS>: take no address from it; keep until `mr export` with the whole chain finds nothing in its swept or dropped shapes" | O | FJ1 | fj1_succ_order_and_at14 | |
 | §5d | L20744 | "Mint plates only for its changed seats" | S's kit sheets: mk1 plates for seat @2 only (letter H, round 1), H's ms1 plate in Carol's kit, the set id, digest and seat-check lines of S; R's: every seat's plates (every seat changed) | O | FJ1 | fj1_succ_kit_sheets_changed_seats_only | |
@@ -6346,7 +6346,7 @@ canonical rule 1), and every golden output Build impact (18) lists.
 | §5d | L19997 | "the cards given with `--supersedes`, `--addendum-to` or `--card` are not siblings" | S's run with `--sibling N` in place of `--no-other-cards-on-these-paths`: exit 0, no collision; with `--sibling X` too: X compared as today; (whole-diff r1 d I-5) with `--sibling Y` too, Y a set made by `create` with `--shapes <N.shapes> --seat-map B,L,M --keys B0r0 L1r0 M2r0`, roles alice=creator:B, bob=heir:L, carol=cosigner:M and `--hot-cold-seed`: exit 1, stderr holds a line starting "mr: this card's seat @0 collides with set <idY>'s seat @0 (the same master fingerprint at the same origin path)"; (whole-diff r1 N1) that line holds "(`--replace @<j>`, §3)" and no "--round" (a successor run refuses `--round`: exit 2, "cannot be used with"); the refused command with `--round @0=1` added: exit 2; with its seat @0 key at round 1 (`@0=B0r1`) and `--replace @0 --word1 @0=<B word 1>` added, the remedy as printed: exit 0; (whole-diff r2 I-1, the successor text names card seats) with `--sibling Y3` in its place, Y3 a set made with `--shapes <N.shapes> --seat-map P,L,K --accept-typed-letter @2 --round @2=1 --keys P0r0 L1r0 H2r1`, roles alice=creator:P, bob=heir:L, carol=cosigner:K and `--hot-cold-seed`: exit 1, stderr holds the line "mr: this card's seat @2 collides with set <idY3>'s seat @2 (the same master fingerprint at the same origin path): one key on two cards; bump the colliding seats' rounds (`--replace @<j>`, §3), or, for a move, every seat's (§4)" | A | FJ1 | fj1_succ_sibling_exemption | |
 | §5d | L20009 | "a role naming a replaced seat's old letter is refused by them as any unused letter is, never remapped" | S's command with `--role carol=cosigner:F` (F replaced by H): exit 1, today's unused-letter refusal, exactly "mr: role carol lists seed F, which no seat of this card uses and no bundle entry names; the seats of this card use letters B, C, H: a seed's letter is the block its word 1 falls in (`letter X: word 1 …`)" (role refusals run before "no kit holds seed H") | P | FJ1 | fj1_succ_role_old_letter_refused | |
 | §5d | L19895 | "`--bundle-card` and `--bundle-account` are refused with `--supersedes`" | S's and R's commands with `--bundle-account B:84:0`: exit 2, clap's conflict text | P | FJ1 | fj1_succ_bundle_flags_usage | |
-| §5d | L19892 | "A room successor takes the predecessor's bundle list" | NT (`fj1_common::nt()`, above); its room successor (R's command with `--supersedes NT` and `--shapes` a file of NT's blocks): horizon 20 and the same bundle entry, and (J1 plan Q16 = A1: its guardrails read the horizon it takes) stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 23 ("; with `--horizon 25`: 25, and stdout holds "horizon: 25 years: the heir's default scan covers epochs 0 … 29 ("; (J1 plan Q16 = A1, a carry-over) S's command with `--supersedes NT` (`fj1_common::s_(&nt)`): exit 0, its horizon 20, and stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 23 ("; (J1 plan Q16 = B3, owner ruling 2026-10-15: a successor keeps its horizon whatever its own shapes' epoch axis) RT, R's command with `--supersedes NT` as written (`--shapes` N's blocks, no epoch axis, no `--horizon`): exit 0, its horizon 20, stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 0 (" and exactly one line that begins "horizon: ", and `mr decode` of its strings with `--network testnet`: exit 0, stdout holds "horizon: 20 years"; the same with `--horizon 25`: exit 0, its horizon 25, and stdout holds "horizon: 25 years: the heir's default scan covers epochs 0 … 0 ("; RT's carry-over successor, `--supersedes RT --card NT --no-other-addenda --replace @2 --word1 @2=H1 --keys @0=B0r1 @1=C1r1 @2=H2r2 --role alice=creator:B --role bob=heir:C --role carol=cosigner:H --hot-cold-seed`: exit 0, its horizon 20, stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 0 (", and `mr decode` of its strings with `--network testnet`: exit 0, stdout holds "horizon: 20 years"; (a first card keeps §3's refusal) N's command with `--horizon 20`: exit 1, a stderr line exactly "mr: `--horizon`: this card has no epoch axis, so no e_hi to move (§3)" | A | FJ1 | fj1_succ_room_takes_fields | |
+| §5d | L19892 | "A room successor takes the predecessor's bundle list" | NT (`fj1_common::nt()`, above); its room successor (R's command with `--supersedes NT` and `--shapes` a file of NT's blocks): horizon 20 and the same bundle entry, and (J1 plan Q16 = A1: its guardrails read the horizon it takes) stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 23 ("; with `--horizon 25`: 25, and stdout holds "horizon: 25 years: the heir's default scan covers epochs 0 … 29 ("; (J1 plan Q16 = A1, a carry-over) S's command with `--supersedes NT` (`fj1_common::s_(&nt)`): exit 0, its horizon 20, and stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 23 ("; (J1 plan Q16 = B3, owner ruling 2026-10-15: a successor keeps its horizon whatever its own shapes' epoch axis) RT, R's command with `--supersedes NT` as written (`--shapes` N's blocks, no epoch axis, no `--horizon`): exit 0, its horizon 20, stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 0 (" and exactly one line that begins "horizon: ", and `mr decode` of its strings with `--network testnet`: exit 0, stdout holds "horizon: 20 years"; the same with `--horizon 25`: exit 0, its horizon 25, and stdout holds "horizon: 25 years: the heir's default scan covers epochs 0 … 0 ("; RT's carry-over successor, `--supersedes RT --card NT --no-other-addenda --no-other-retired-cards --replace @2 --word1 @2=H1 --keys @0=B0r1 @1=C1r1 @2=H2r2 --role alice=creator:B --role bob=heir:C --role carol=cosigner:H --hot-cold-seed`: exit 0, its horizon 20, stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 0 (", and `mr decode` of its strings with `--network testnet`: exit 0, stdout holds "horizon: 20 years"; (a first card keeps §3's refusal) N's command with `--horizon 20`: exit 1, a stderr line exactly "mr: `--horizon`: this card has no epoch axis, so no e_hi to move (§3)" | A | FJ1 | fj1_succ_room_takes_fields | |
 | §5d | L20521 | "`create` prints no address for an addendum or a successor" | S's run: no address line; AT4 with `--shape 0` and `--shape 1` and <chain cards> `--card <N's strings>`; AT5 lines for seats @0, @1, @2 | O | FJ1 | fj1_succ_at4_at5 | |
 | §5d | L20142 | "the next hot child of seed <P>: give " | HN, `--supersedes HN --no-other-addenda --replace @2 --keys @0=B0r0 @1=D1r0` (roles as HN): exit 1, stderr exactly "mr: `--replace @2`: seat @2 is the hot seat, and the successor takes the next hot child of seed B: give `--hot-child B:24`, with seed B in `--seeds`, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes\|no`, and `--hot-parent-fp <fp>`, seed B's master fingerprint; give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too" | P | FJ1 | fj1_hot_at80_parent_kept | |
 | §5d | L20142 | "followed by H-K's hot flags (without `--retire-child`)" | (run what you print) the same with `--hot-child B:24 --seeds "<B words>"` added: exit 0; and with the record form (`--hot-child B:24 --hot-record B/24/1=<X1's word 1> --hot-key` its records at the four account paths and at m/270028'/1'/34' `--hot-parent-passphrase no --hot-parent-fp <B's fp>`): exit 0 | O | FJ1 | fj1_hot_at80_flags_run | |
@@ -6459,7 +6459,7 @@ fixtures N, A, S, X and HN, and their notations `L<i>r<r>`, `L1`,
   `RN.shapes` one block `template` J1_TEMPLATE, `slots none`.
 - **RSA** (addendum of RS adding co-signer Gina at @2, RN given as a
   retired card): `mr create --network testnet --addendum-to RS --card
-  RN --no-other-addenda --shapes RA.shapes --word1 @2=G1 --keys
+  RN --no-other-addenda --no-other-retired-cards --shapes RA.shapes --word1 @2=G1 --keys
   @0=FX1.B0r0 @2=G2r0 --role alice=creator:B --role bob=heir:H --role
   gina=cosigner:G --root-letters B,D --no-other-cards-on-these-paths`.
 - **RS2** (carry-over successor of RN replacing both root-made seats
@@ -6468,7 +6468,7 @@ fixtures N, A, S, X and HN, and their notations `L<i>r<r>`, `L1`,
   @1=H1 --keys @0=C0r1 @1=H1r1 --role alice=creator:C --role bob=heir:H
   --root-letters B,D --no-other-cards-on-these-paths`. **RS2A**: `mr
   create --network testnet --addendum-to RS2 --card RN
-  --no-other-addenda --shapes RS2A.shapes --word1 @2=G1 --keys
+  --no-other-addenda --no-other-retired-cards --shapes RS2A.shapes --word1 @2=G1 --keys
   @0=C0r1 @2=G2r0 --role alice=creator:C --role bob=heir:H --role
   gina=heir:G --root - --root-letters B,D
   --no-other-cards-on-these-paths`, stdin FX1 (never read),
@@ -6588,9 +6588,9 @@ rewritten by the J2 plan fold), and every golden output Build impact
 | §5e | L21810 | "Confirm that this `--root` run is the root's first card on this network, or a re-run at that card's sitting." | (produced by §5e, AT24) `mr create --help` and `mr create -h` each hold AT24 whole, under `--root-first-card` | O | FJ2 | fj2_at24_help_text | |
 | §5e | L21810 | "the line \"root <n>: you attested this is its first card on <network>\"" | (produced by §5e, AT26) RN: exit 0; its stdout's line "root 1 has now made letters B and D; it makes no other card" is followed at once by "root 1: you attested this is its first card on testnet"; RBR's by "root 1: you attested this is its first card on testnet" after "root 1 has now made letters E and F; it makes no other card" | O | FJ2 | fj2_at26_report_line | |
 | §5e | L21780 | "It is taken only with `--addendum-to` or `--supersedes`" | RN's command with `--root-letters B,D`: exit 2, clap's own text naming `--addendum-to` and `--supersedes` (a missing requirement, "the following required arguments were not provided", not a conflict: deferred minor r1 M5); RA's command with `--root-letters A` and with `--root-letters B,Q`: exit 2, clap's invalid-value text; RA's with `--root-letters b,d,d`: exit 0, the same card as RA (RA's with `--root-letters B,D,K` is `fj2_root_letters_no_seat`); (produced by §5e *The new-root form*, part 1b, its <list>) RBA's command with `--root-letters b,b`: exit 1, AT21 exactly as `fj2_at21_text`'s, each command holding `--root-letters B` | F | FJ2 | fj2_flag_root_letters_values | |
-| §5e | L21780 | "A letter that no seat of any chain card given to the run has" | (produced by §5e *Root-made seats*, AT87c) RA's command with `--root-letters B,D,K`: exit 1, stderr exactly "mr: `--root-letters`: letter K fills no seat of the cards given (their letters: B and D). Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if K is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave K out"; RA's command with `--root-letters B,F` and `--sibling <N's strings>` in place of `--no-other-cards-on-these-paths` (F is a seat's letter only on J1's N, another set): exit 1, the same text with F in place of K; RSA: exit 0, its stdout holds AT28 with `--card <RS's strings> --card <RN's strings>` (D is on RN, retired); RSA without `--card RN`: exit 1, the same text with D in place of K and "(their letters: B and H)"; RSA without `--card RN` and with `--root-letters B`: exit 0, its AT28 with `--card <RS's strings>` alone | P | FJ2 | fj2_root_letters_no_seat | |
+| §5e | L21780 | "A letter that no seat of any chain card given to the run has" | (produced by §5e *Root-made seats*, AT87c) RA's command with `--root-letters B,D,K`: exit 1, stderr exactly "mr: `--root-letters`: letter K fills no seat of the cards given (their letters: B and D). Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if K is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave K out"; RA's command with `--root-letters B,F` and `--sibling <N's strings>` in place of `--no-other-cards-on-these-paths` (F is a seat's letter only on J1's N, another set): exit 1, the same text with F in place of K; RSA: exit 0, its stdout holds AT28 with `--card <RS's strings> --card <RN's strings>` (D is on RN, retired); RSA without `--card RN`, and the same with `--root-letters B`: exit 1, stderr exactly AT90 "mr: card <dRS> replaced card <dRN>, which is not given: give card <dRN> with `--card`, and each addendum of it; `--no-other-retired-cards` says every retired card of this chain is given" (Fable whole-diff fold J create I-1) | P | FJ2 | fj2_root_letters_no_seat | |
 | §5e | L21820 | "a letter left out keeps that seat's old-root seed on this card" | (produced by §5e *Root-made seats*, AT26b) RBR: exit 0, its stdout holds, before any prompt, the line "`--root-letters B`: root-made seats @0; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in B, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card"; RS (no `--root`) and RA: no line of their stdout begins "`--root-letters" | P | FJ2 | fj2_root_letters_printed_back | |
-| §5e | L21883 | "If any line \"root … made letters …\" in the kit notes of this set's cards" | (produced by §5e *Root-made seats*, AT26b and AT22, with the kit lines of a new-root successor; review r1 I4) RNR: exit 0, its creator kit notes hold the index line beginning "root 1 made letters E (" (RN's say B and D); RNR's successor with a third root keeping F: `mr create --network testnet --supersedes RNR --card RN --no-other-addenda --root - --root-first-card --root-letters B,D,E,F --seat-map G,F --replace @0 --word1 @0=<G1 of root_with_letters("G")> --keys @0=<its G0r2> @1=FX4.F1r1 --role alice=creator:G --role bob=heir:F --no-other-cards-on-these-paths` and the tip, stdin `root_with_letters("G")`: exit 1, stderr exactly "mr: A new root cannot back seats @1: they come from your old root's words. Giving @0 a new root would leave you two root plates to guard, each backing part of the set. Give @0 an ordinary seed with its own plate, or replace every seat your old root made (@0 and @1) to have one new root back them all", nothing read from stdin; the same with `--root-letters B,D` (the first card's line alone): its stdout holds, before any prompt, exactly "`--root-letters B,D`: root-made seats none; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in B,D, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card" | P | FJ2 | fj2_root_letters_every_kit_line | |
+| §5e | L21883 | "If any line \"root … made letters …\" in the kit notes of this set's cards" | (produced by §5e *Root-made seats*, AT26b and AT22, with the kit lines of a new-root successor; review r1 I4) RNR: exit 0, its creator kit notes hold the index line beginning "root 1 made letters E (" (RN's say B and D); RNR's successor with a third root keeping F: `mr create --network testnet --supersedes RNR --card RN --no-other-addenda --no-other-retired-cards --root - --root-first-card --root-letters B,D,E,F --seat-map G,F --replace @0 --word1 @0=<G1 of root_with_letters("G")> --keys @0=<its G0r2> @1=FX4.F1r1 --role alice=creator:G --role bob=heir:F --no-other-cards-on-these-paths` and the tip, stdin `root_with_letters("G")`: exit 1, stderr exactly "mr: A new root cannot back seats @1: they come from your old root's words. Giving @0 a new root would leave you two root plates to guard, each backing part of the set. Give @0 an ordinary seed with its own plate, or replace every seat your old root made (@0 and @1) to have one new root back them all", nothing read from stdin; the same with `--root-letters B,D` (the first card's line alone): its stdout holds, before any prompt, exactly "`--root-letters B,D`: root-made seats none; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in B,D, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card" | P | FJ2 | fj2_root_letters_every_kit_line | |
 | §5e | L21780 | "The letters your set's roots made, as every line" | (produced by §5e *Root-made seats*) `mr create --help` and `-h` each hold the `--root-letters` help whole | O | FJ2 | fj2_flag_root_letters_help | |
 | §5e | L21780 | "`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made" | (produced by §5e *Root-made seats*) RB, `--supersedes RB --no-other-addenda --root - --root-first-card --seat-map E,C,D --replace @0 --word1 @0=FX4.E1 --keys @0=FX4.E0r1 @1=C1r0 @2=D2r0` (roles as RB with `alice=creator:E`): exit 2, stderr holds exactly that text, nothing read from stdin | P | FJ2 | fj2_flag_root_letters_required_with_new_root | |
 | §5e | L21746 | "`create --addendum-to` given `--root -` is refused, exit 1, with AT21" | (replaces `fj1_later_card_root_and_seat_map_usage`'s `--root` half) J1's A command with `--root -` and with `--root - --root-first-card`: exit 1, AT21 in its form without `--root-letters` (not T25, not clap's text), nothing read from stdin; its option (2) is the *Without `--root-letters`* form, not *No seat for a new root*; J1's A command with `--root -` and no `--seat-map`: exit 1, AT21, not T16; J1's S command with `--root -`: exit 2, AT23 (T25), nothing read from stdin | P | FJ2 | fj2_flag_root_with_later_card | |
@@ -6599,7 +6599,7 @@ rewritten by the J2 plan fold), and every golden output Build impact
 | §5e | L21899 | "`--root - --root-first-card --seat-map <map>`" | (run what you print, option (2)) RBR (AT21 (2)'s command, the text inside its one backtick pair, KEY, WORD1 and <file> filled, and "…" as §5d and §5e item 9 list it (no consent flag: RBA's run was given none and RB was made with none; RBR needs none, since no seat spends alone in RB's or RBA's shape, and passes at once): the tip, the roles, the sibling answer, the kept seats' keys at round 1): exit 0; AT77 "seat @0: letter E replaces B, round 1: a new seed (seed replacement)"; AT9, in this order, exactly "shape 0 (id <id>): new on this card", "shape 1 (id <id>): new on this card" and "shape 0 (id <id>) of card <dRB>: dropped by this card: sweep its funds into a shape of this card" (RB's Fingerprints TLV and @0's new seed change shape 0's display id: §5d *Reports*, a room successor reports such a shape as dropped and new); `mr decode RBR` gives seats @0 … @3 letters E, C, D, F, rounds 1, 1, 1, 0 | O | FJ2 | fj2_at21_option2_runs | |
 | §5e | L21929 | "any other added seat (a co-signer's, or one whose letter the run names nowhere) gets an ordinary seed at its new letter" | (produced by §5e *AT21*, Letters) RBAc: AT21 as `fj2_at21_text` but "make the new root with letters E, then run", "with the new person's seat added as seat @3, filled by an ordinary seed at F" and the same command (part 4a's `--keys @3=KEY --word1 @3=WORD1`, `--seat-map E,C,D,F`); run filled with an ordinary seed F at @3 (`--keys @3=F3r0 --word1 @3=F1`, `--role gina=cosigner:F`) and the root `root_with_letters("E")` (@0's KEY and WORD1 its child E's record at round 1 and first word, <file> RBR.shapes, and "…" as `fj2_at21_option2_runs`'s: the tip, `--role alice=creator:E --role carol=cosigner:C --role dan=cosigner:D` beside gina's, the sibling answer and `--keys @1=C1r1 @2=D2r1`): exit 0 | P | FJ2 | fj2_at21_cosigner_seat_ordinary | |
 | §5e | L21929 | "run this command again with `--root-letters <L>,<L>…`" | (produced by §5e *AT21*, Without `--root-letters`) RBAn: exit 1, AT21 whose option (2) reads exactly "(2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command", the line ending there; option (1)'s command without `--root-letters` | P | FJ2 | fj2_at21_without_root_letters | |
-| §5e | L21929 | "reads \"(none is left on this set's live cards)\", <R> is empty, part 4" | (produced by §5e *AT21*, <seats> empty) RS2A: exit 1, AT21 whose option (2) holds "replaces every seat root 1 made (none is left on this set's live cards) with a new root's children" and "make the new root with letters E, then run", whose command holds "--root - --root-first-card --seat-map C,H,E" and no "--replace", and whose <file> clause reads "with the new person's seat added as seat @2, filled by the new root's child at E", followed at once by " (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)", the line ending there; RS2A without `--card RN`: exit 1, AT87c for letter B, "(their letters: C and H)"; (run what you print) that command, filled (`--keys @2=<E2r0 of root_with_letters("E")> --word1 @2=<its E1>`, `--shapes` RS2's block then RS2A's block, "…" as §5d and §5e item 9 list it: the tip, `--role alice=creator:C --role bob=heir:H --role gina=heir:E`, `--keys @0=C0r2 @1=H1r2`, the sibling answer, and no consent flag, since RS2A's run was given none and RS2 and RN were made with none), stdin `root_with_letters("E")`: exit 1, stderr's last line exactly "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept" (the refusal the clause foretells: RS2A's shape puts @0, which spends alone in RS2's shape, in a quorum on one card), stdout holds no "card digest:"; then (the clause's run-again) the same command with `--hot-cold-seed` added, stdin `root_with_letters("E")`: exit 0; AT26b reads "root-made seats none" | P | FJ2 | fj2_at21_no_live_root_seat | |
+| §5e | L21929 | "reads \"(none is left on this set's live cards)\", <R> is empty, part 4" | (produced by §5e *AT21*, <seats> empty) RS2A: exit 1, AT21 whose option (2) holds "replaces every seat root 1 made (none is left on this set's live cards) with a new root's children" and "make the new root with letters E, then run", whose command holds "--root - --root-first-card --seat-map C,H,E" and no "--replace", and whose <file> clause reads "with the new person's seat added as seat @2, filled by the new root's child at E", followed at once by " (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)", the line ending there; RS2A without `--card RN`: exit 1, stderr exactly AT90 "mr: card <dRS2> replaced card <dRN>, which is not given: give card <dRN> with `--card`, and each addendum of it; `--no-other-retired-cards` says every retired card of this chain is given" (Fable whole-diff fold J create I-1); AT21's two commands hold `--card <RN's strings> --no-other-addenda --no-other-retired-cards --network testnet`; (run what you print) that command, filled (`--keys @2=<E2r0 of root_with_letters("E")> --word1 @2=<its E1>`, `--shapes` RS2's block then RS2A's block, "…" as §5d and §5e item 9 list it: the tip, `--role alice=creator:C --role bob=heir:H --role gina=heir:E`, `--keys @0=C0r2 @1=H1r2`, the sibling answer, and no consent flag, since RS2A's run was given none and RS2 and RN were made with none), stdin `root_with_letters("E")`: exit 1, stderr's last line exactly "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept" (the refusal the clause foretells: RS2A's shape puts @0, which spends alone in RS2's shape, in a quorum on one card), stdout holds no "card digest:"; then (the clause's run-again) the same command with `--hot-cold-seed` added, stdin `root_with_letters("E")`: exit 0; AT26b reads "root-made seats none" | P | FJ2 | fj2_at21_no_live_root_seat | |
 | §5e | L22023 | "A new root would make no seed here: a root makes only the creator's and the heirs' seeds" | (produced by §5e *AT21*, No seat for a new root; review r1 I5) RS2A with `--role gina=cosigner:G` in place of `gina=heir:G`: exit 1, stderr one line, beginning "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (", its option (1) command holding `--root-letters B,D …` and ending at its closing backtick, followed at once by exactly ". A new root would make no seed here: a root makes only the creator's and the heirs' seeds" and nothing after it; no "(2)", no "make the new root"; nothing read from stdin | P | FJ2 | fj2_at21_no_seat_for_new_root | |
 | §5e | L21929 | "When no letter is fresh (§5d *Fresh letters*), AT17 for the first seat the addendum run adds prints in place of AT21" | LX's live base card, an addendum adding seat @<s> with `--root - --root-letters K`: exit 1, AT17 "no letter is free for seat @<s>: …" with its way out (`fj2_at17_text`), no AT21 | P | FJ2 | fj2_at21_no_fresh_letter | |
 | §5e | L21929 | "the hot seat @<h> included when root <n> made its parent" | (produced by §5e *AT21*, <seats>, H-S, the new-root source line) RH = `root_fixtures::j4()` on testnet with `--root-first-card`; an addendum of RH adding heir seat @3 (`--word1 @3=G1 --keys @0=FX1.B0r0 @3=G3r0`, RH's roles `--role alice=creator:B,D --role bob=heir:D` and `--role gina=heir:G`, `--shapes` one block `template wsh(multi(2,@0,@3))`) with `--root - --root-letters B,D`: exit 1; AT21's <seats> "@0, @1 and @2", its parenthesis ", the hot seat @2 included when root 1 made its parent", its command's part 3 `--seat-map <map>` with `hot` at @2, part 5 "--replace @2 --hot-child <P'>:24 --first-hot-child <P'>" (inside the command's one backtick pair) with <P'> @0's new letter; the line ends "…, and one left out is dropped (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again); seed <P'> is the new root's child: `create` derives it; give no seed and no records for it"; that command, run with R = `root_with_letters` of the letters AT21 names and the keys it asks for (each KEY the record of R's child at that seat's new letter, @0 and @1 at round 1 and @3 at round 0, each WORD1 that child's first word, <file> RH's two blocks then the added block), and "…" as §5d and §5e item 9 list it (the tip, RH's roles with each replaced letter its new one, `--role alice=creator:<P'>,<L1> --role bob=heir:<L1>`, <L1> @1's new letter, `--role gina=heir:<L+>` and the sibling answer; no consent flag: the addendum run was given none and RH was made with none), and neither seed <P'> nor the new child's records: exit 1, stderr's last line exactly "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept" (the refusal the clause foretells: the added shape puts @0, which spends alone in J1_TEMPLATE, in a quorum on one card), stdout holds no "card digest:"; then (the clause's run-again) the same command with `--hot-cold-seed` added: exit 0 (produced by §5e *The new-root form*, AT80 deferred: step 9 gives no AT80) | P | FJ2 | fj2_at21_hot_parent_root_made | |
@@ -6644,7 +6644,7 @@ rewritten by the J2 plan fold), and every golden output Build impact
 | §5e | L22145 | "The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`." | (produced by §5e *Letters run out*) LX's run of `fj1_add_no_free_letter_refused`: exit 1, stderr exactly "mr: no letter is free for seat @<i>: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, … and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys"; `fj1_hot_no_free_letter_for_new_parent`'s run the same with "for the hot seat's new parent seed" | P | FJ2 | fj2_at17_text | |
 | §5e | L22186 | "\"A set has 16 letters, A to P, and a letter stays used while its" | (run what you print) `mr procedure a-new-set-when-letters-run-out`: exit 0, stdout exactly the title "A new set when letters run out", an empty line and the four paragraphs §5e gives, wrapped by `scripts/fold-i-clean-procedures.py`; the page holds "`--round @J=R`, J that seat's number" and "--round @J=R --keys @J=KEY", and no "@<j>" | O | FJ2 | fj2_proc_page_new_set | |
 | §5e | L22186 | "Run `mr create --network NET --shapes FILE --seat-map MAP --round" | (run what you print) the page's command filled from LX: carried seed K at @0 and a new seed A at @1, `--shapes` one block `template wsh(multi(2,@0,@1))` `slots none`, `--seat-map K,A --round @0=1 --keys @0=K0r1 @1=A1r0 --role alice=creator:K --role zed=cosigner:A`, one `--sibling` per card of LX, the tip: exit 0, today's `letter_reuse` warning for A, and the order of a move (§7 `create`); the same with `--round @0=0` (K0r0): exit 1, the collision refusal naming seat @0 | O | FJ2 | fj2_proc_page_new_set_command_runs | |
-| §5e | L22186 | "\"Adding a person: the new person gets an ordinary seed at a free" | (run what you print) `mr procedure adding-a-person-addendum`: exit 0, stdout exactly its title "Adding a person (addendum)", an empty line and the four paragraphs §5e gives; the page's `mr verify MR1_CARD --network NET --digest DIGEST` filled from J1's A (A's strings, testnet, <dA>): exit 0, the first line of its stdout that begins "card digest: " continues with <dA>'s first 8 characters; the third paragraph holds "a holder without `mr` reads instead the last 8 characters of the card's first string"; the second holds "with every other card of this set as `--card`, and `--no-other-addenda` when none of them is an addendum of the live card"; (run what you print) step 3 followed for RSA's inputs (RS live, RN retired, given as `--card`, no addendum of RS): `--no-other-addenda` given, exit 0 (RSA's own command) | O | FJ2 | fj2_proc_page_adding_a_person | |
+| §5e | L22186 | "\"Adding a person: the new person gets an ordinary seed at a free" | (run what you print) `mr procedure adding-a-person-addendum`: exit 0, stdout exactly its title "Adding a person (addendum)", an empty line and the four paragraphs §5e gives; the page's `mr verify MR1_CARD --network NET --digest DIGEST` filled from J1's A (A's strings, testnet, <dA>): exit 0, the first line of its stdout that begins "card digest: " continues with <dA>'s first 8 characters; the third paragraph holds "a holder without `mr` reads instead the last 8 characters of the card's first string"; the second holds "with every other card of this set as `--card`, and `--no-other-addenda` when none of them is an addendum of the live card, `--no-other-retired-cards` when the live card replaced an earlier card,"; (run what you print) step 3 followed for RSA's inputs (RS live, RN retired, given as `--card`, no addendum of RS): `--no-other-addenda` and `--no-other-retired-cards` given (Fable whole-diff fold J create I-1), exit 0 (RSA's own command) | O | FJ2 | fj2_proc_page_adding_a_person | |
 | §5e | L22186 | "\"Replacing a seat: the seat keeps its number and" | (run what you print) `mr procedure replacing-a-seat`: exit 0, stdout exactly its title "Replacing a seat", an empty line and the four paragraphs §5e gives; its dry run, J1's S command without `--keys @2=H2r1`: exit 1, stderr holds "seat @2 (letter H): export its key at m/270028'/1'/34'"; the page holds "`--keys @I=KEY`, I the seat's number", "`--word1 @I=WORD1`", "`--word1 @I=`" and "Give `--replace @I` for each seat to replace, I the seat's number", and no "@<i>=" and no "--replace @<i>" | O | FJ2 | fj2_proc_page_replacing_a_seat | |
 | §5e | L22186 | "`mr procedure` lists, after \"The journal\", in this order" | `mr procedure`: exit 0, its last three lines exactly "adding-a-person-addendum: Adding a person (addendum)", "replacing-a-seat: Replacing a seat" and "a-new-set-when-letters-run-out: A new set when letters run out", after "the-journal: The journal"; `mr --help` prints the three pages after "The journal", in that order, word for word (the test `fi_help_prints_the_thirteen_procedures_word_for_word`, extended) | O | FJ2 | fj2_proc_list_and_help | |
 | §5e | L22156 | "next: put this card in every kit; see `mr procedure adding-a-person-addendum`" | (produced by §5e, AT32) J1's A and RA: exit 0, the last line of stdout is exactly that text; J1's S: no such line | O | FJ2 | fj2_at32_last_line | |
@@ -6977,7 +6977,7 @@ rewritten by the J3 build): `m11_address_compromised_hot_off_row_refused`,
 | §5f | L23630 | "every seat AT41 lists (the compromised seats) and every seat AT43 lists (the gone seats of the live chain), each once, ascending" | (plan step S, lesson (a): <R>'s two sources apart and both) N, `ms1@2 --held @0` (AT41's list only): the command line is "then run this, KEY each seat's key exported as above and WORD1 its new seed's first word (a seed you hold may also go in `--seeds`): `mr create --supersedes <N's strings> --no-other-addenda --network testnet --replace @2 --keys @2=KEY --word1 @2=WORD1 …`" and the consent clause; N, `--destroyed ms1@0 --destroyed signer@0 --held @1` (AT43's list only): after "next:" exactly line 2a, "seat @0: fresh letter A: choose word 1 from A's words (abandon … avocado), and dice or pills for the rest", line 5, "seat @0 (letter A): export its key at m/270028'/1'/32'", the command line with `--replace @0 --keys @0=KEY --word1 @0=WORD1` and line 10; N, `ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1` (both): exactly line 2a, the @0 line, "seat @2: fresh letter D: choose word 1 from D's words (copy … divide), and dice or pills for the rest", line 5, "seat @0 (letter A): export its key at m/270028'/1'/32'", "seat @2 (letter D): export its key at m/270028'/1'/34'", the command line with `--replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --keys @2=KEY --word1 @2=WORD1` and line 10 | O | FJ3 | fj3_at47_r_sources | |
 | §5f | L23641 | "*replaced* when `@<p>` is in <R>, or the parent fills no seat and is named plain by a letter item or both its carriers are destroyed; *kept* otherwise" | (plan step S, lesson (a): each trigger of the parent's fate) HN, `--destroyed ms1@0 --destroyed signer@0 --held @1` (`@<p>` in <R> through AT43): a line starting "seat @2 is the hot seat and its parent B (seat @0) is replaced: the successor takes a first hot child of A, seat @0's new seed, never another child of B, " and the command line "then run this, KEY …: `mr create --supersedes <HN's strings> --no-other-addenda --network testnet --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --hot-child A:24 --first-hot-child A …`" and the consent clause; HS, `--destroyed ms1@E --destroyed signer@E --held @0,@1` (both carriers): the first two lines after "next:" are line 2a and "the hot seat's new parent seed, which fills no seat: fresh letter A: choose word 1 from A's words (abandon … avocado), and dice or pills for the rest; list it in your creator role" and a line starts "seat @2 is the hot seat and its parent E, which fills no seat, is replaced: "; HS, `hot --held @0,@1` (kept, a parent filling no seat): after "next:" exactly (no line 2a: no line 3 or 4) H-K's hot line "seat @2 is the hot seat: the successor takes the next hot child of E, above index 0, the stolen child's, with seed E in `--seeds`, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes\|no`; give every card of another set that holds a child of E as `--sibling`: the new child must sit above that set's children too; `--retire-child E/24/I` below names one other child of E, I its index: …" (no `--hot-parent-fp`), "then run this: `mr create --supersedes <HS's strings> --no-other-addenda --network testnet --replace @2 --hot-child E:24 --retire-child E/24/I …`" with the consent clause, and line 10; HN, `--destroyed hot --held @0,@1` and HS, `--destroyed ms1@E --held @0,@1`: exit 0, no line "next:" | O | FJ3 | fj3_at47_fate_triggers | |
 | §5f | L23655 | "if B … P then cannot give every letter the step needs, it takes A as usual and the root line does not print (condition (iii))" | (plan step S, lessons (a) and (b): the A skip against conditions (ii) and (iii)) RN, `--destroyed root --destroyed signer@0 --root-letters B,D --held @1` (<R> = @0 lacks the root-made @1: condition (ii) fails): after "next:" exactly line 2a, "seat @0: fresh letter A: …", line 5, "seat @0 (letter A): export its key at m/270028'/1'/32'" and the command line `mr create --supersedes <RN's strings> --no-other-addenda --network testnet --root-letters B,D --replace @0 --keys @0=KEY --word1 @0=WORD1 …` with the consent clause, no root line and no line 10; RN with three addenda whose new seats @2 … @13 take C, E, F, G, H, I, J, K, L, M, N and O (only A and P free), each as `--card`, `root --root-letters B,D --held @0` (condition (iii) fails): exactly line 2a, "seat @0: fresh letter A: …", "seat @1: fresh letter P: choose word 1 from P's words (useless … zoo), and dice or pills for the rest", line 5, AT76 for @0 (A, m/270028'/1'/32') and @1 (P, m/270028'/1'/33'), and the command line `mr create --supersedes <RN's strings> --card <the first addendum's strings> --card <the second's> --card <the third's> --network testnet --root-letters B,D --replace @0 … --replace @1 … …` (no `--no-other-addenda`) with the consent clause; no root line, no line 10 | O | FJ3 | fj3_at47_root_line_conditions | |
-| §5f | L23646 | "the positional card included when it is not the live base card, in the order given; then `--no-other-addenda` when none of them is an addendum of the live base card" | (plan step S, lesson (a): <card strings> and <chain flags>) HN positional with `--card <HN1's strings>` (HN retired), `ms1@1 --held @0`: after "next:" exactly line 2a, "seat @1: fresh letter A: …", line 5, "seat @1 (letter A): export its key at m/270028'/1'/33'", "then run this, KEY …: `mr create --supersedes <HN1's strings> --card <HN's strings> --no-other-addenda --network testnet --replace @1 --keys @1=KEY --word1 @1=WORD1 …`" with the consent clause, and line 10; N with `--card <A's strings>`, `ms1@2 --held @0`: the command `mr create --supersedes <N's strings> --card <A's strings> --network testnet --replace @2 --keys @2=KEY --word1 @2=WORD1 …` (no `--no-other-addenda`); (run what you print) it with KEY = A2r1, WORD1 = A1 and "…" = `--keys @0=B0r0 @1=C1r0 @3=G3r0 --role alice=creator:B --role bob=heir:C --role carol=cosigner:A --role dan=cosigner:G --hot-cold-seed --no-other-cards-on-these-paths --height H --time T`: exit 0, "seat @2: letter A replaces F, round 1: a new seed (seed replacement)"; N with `--card <N's strings>` (a card given twice is read once), `ms1@2 --held @0`: the command line of `fj3_at47_text_carry_over`, no `--card`; (J3 plan review r1 L I-2: a copy read once in the sweep order) that N, N run: "sweep order: shape 0 of card <dN>" | P | FJ3 | fj3_at47_chain_flags | |
+| §5f | L23646 | "the positional card included when it is not the live base card, in the order given; then `--no-other-addenda` when none of them is an addendum of the live base card" | (plan step S, lesson (a): <card strings> and <chain flags>) HN positional with `--card <HN1's strings>` (HN retired), `ms1@1 --held @0`: after "next:" exactly line 2a, "seat @1: fresh letter A: …", line 5, "seat @1 (letter A): export its key at m/270028'/1'/33'", "then run this, KEY …: `mr create --supersedes <HN1's strings> --card <HN's strings> --no-other-addenda --no-other-retired-cards --network testnet --replace @1 --keys @1=KEY --word1 @1=WORD1 …`" with the consent clause, and line 10; N with `--card <A's strings>`, `ms1@2 --held @0`: the command `mr create --supersedes <N's strings> --card <A's strings> --network testnet --replace @2 --keys @2=KEY --word1 @2=WORD1 …` (no `--no-other-addenda`); (run what you print) it with KEY = A2r1, WORD1 = A1 and "…" = `--keys @0=B0r0 @1=C1r0 @3=G3r0 --role alice=creator:B --role bob=heir:C --role carol=cosigner:A --role dan=cosigner:G --hot-cold-seed --no-other-cards-on-these-paths --height H --time T`: exit 0, "seat @2: letter A replaces F, round 1: a new seed (seed replacement)"; N with `--card <N's strings>` (a card given twice is read once), `ms1@2 --held @0`: the command line of `fj3_at47_text_carry_over`, no `--card`; (J3 plan review r1 L I-2: a copy read once in the sweep order) that N, N run: "sweep order: shape 0 of card <dN>" | P | FJ3 | fj3_at47_chain_flags | |
 | §5f | L23685 | "`--retire-child <P>/<len>/I` below names one other child of <P>, I its index" | (plan step S; FOLLOWUPS `mr-fold-j3-spec-r1-deferred-minors` M-8, AT47's part; run what you print) `fj3_at47_hk_text`'s command with `--retire-child B/24/I` filled as `--retire-child B/24/1` and "…" as `fj3_at47_hk_runs`': exit 0; stdout holds "seat @2 (hot): child 24/2 of B (letter <X2>) replaces child 24/0 of B (letter X0), round 1: a new child of the same parent" (<X2> the letter of child 24/2 of B) | P | FJ3 | fj3_at47_hk_runs_retire_child | |
 | §5f | L23661 | "and \"the hot seat's new parent seed\" when H-N's <P'> got none" | (plan step S, lesson (a): AT17's <what> for H-N; with "the hot seat's new child", J3 plan review r1 S I-1) HS with three addenda whose new seats @3 … @14 take every letter HS does not name, each as `--card`, `signer@E --held @0,@1`: exit 0; after "next:" exactly one line, "no letter is free for the hot seat's new parent seed and the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys"; no command | O | FJ3 | fj3_at47_letters_short_new_parent | |
 | §5f | L23694 | "the step also needs one free letter for the successor's new hot child" | (J3 plan review r1 S I-1, plan-owned erratum: the new hot child's letter) HS with three addenda whose new seats @3 … @14 take every letter HS does not name, each as `--card`, `hot --held @0,@1` (H-K: `@<h>` in <R>, no other seat replaced): exit 0; after "next:" exactly one line, "no letter is free for the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys"; no command | O | FJ3 | fj3_at47_letters_short_hot_child | |
@@ -7083,6 +7083,35 @@ and D, tip 1,000,000 / 1,900,000,000).
 | §7 *Recovery* | L31669 | "capped at that shape's own last valid epoch" | a card of shape 0 with Δ = 52,560 (last valid epoch 9,488) and shape 1 with Δ = 26,280 (18,977): `--epochs 9489..9489` scans shape 1's (9489, 0), names shape 0 not scanned, and the exhaustive range is epochs 0 … 18977 | A | FX | fx_export_later_shape_past_shape_0_last_epoch | |
 | §7 *Recovery* | L31669 | "capped at that shape's own last valid epoch" | the same two-axes card (shape 0 last valid epoch 9,488, shape 1 18,977): `--epochs 9486..9492` prints shape 0 "epochs 9486 … 9488" and shape 1 "epochs 9486 … 9492" with no "skipped:" line; the swapped card (shape 0 without axis) at `--epochs 3..3` names shape 1 not scanned, with no "skipped:" line | A | FX | fx_export_shape_capped_at_own_last_epoch | |
 
+## Fable whole-diff fold J, create I-1 (FJF)
+
+A spec gap the build conformed to: fresh letters and new seats' rounds
+were read only from the cards given, and retired cards were optional, so
+an addendum or a room successor could re-add a seat a room successor had
+dropped with the dropped seat's seed at round 0, giving the retired
+card's key again (`agent-reports/whole-diff-fold-j-fable-create.md`
+I-1). The plan-owned erratum (§5d *What `create` checks, in order*, step
+4b, AT90; `create`'s `--no-other-retired-cards`) requires every retired
+card on a chain whose live base card is a successor; decision and fix
+text `agent-reports/whole-diff-fold-j-fable-fixtext.md`. Phase **FJF**;
+CLI rows in `crates/mr-cli/tests/fjf_create.rs`, fixtures J1's (N, S
+and the keys of `fj1_common`). **RD**: `--supersedes N
+--no-other-addenda --room 16 --shapes <wsh(multi(2,@0,@1))> --keys
+@0=B0r1 @1=C1r1 --role alice=creator:B --role bob=heir:C
+--hot-cold-seed` (seat @2, seed F, dropped). **RDA(L)**: `--addendum-to
+RD --no-other-addenda <chain> --shapes <wsh(multi(2,@0,@2))> --word1
+@2=L1 --keys @0=B0r1 @2=L2r0 --role alice=creator:B --role bob=heir:C
+--role carol=cosigner:L`. **RD2**: `--supersedes RD --no-other-addenda
+<chain> --room 16 --shapes <wsh(multi(2,@0,@1)), wsh(multi(2,@0,@2))>
+--word1 @2=F1 --keys @0=B0r2 @1=C1r2 @2=F2r0` (roles as RDA(F))
+`--hot-cold-seed`.
+
+| Spec § | Line | Quote | Rule (short) | Kind | Phase | Test-row prefix | Gate |
+|---|---|---|---|---|---|---|---|
+| §5d | L22026 | "replaced card <p>, which is not given: give card <p> with `--card`, and each addendum of it" | (the review's probe) RDA(F), <chain> empty: exit 2, stderr exactly "mr: `--addendum-to`: card <dRD> replaced an earlier card, so this run needs every retired card of its chain with `--card` (each card it replaced, directly or through other successors, and each addendum of those), then `--no-other-retired-cards`: fresh letters and the rounds of new seats are read from every card of the chain"; <chain> `--no-other-retired-cards`: exit 1, stderr exactly "mr: card <dRD> replaced card <dN>, which is not given: give card <dN> with `--card`, and each addendum of it; `--no-other-retired-cards` says every retired card of this chain is given", no card; run as it says, <chain> `--card N --no-other-retired-cards`: exit 1, stderr holds "mr: seed letter F at seat @2 is already used by card <dN> given to this run: a letter is never reused within a chain while its plates are kept. Make a new seed at a free letter. " (AT15), no card; RD2 (a room successor that adds a seat), the same three runs: the same texts with `--supersedes` in the first; RDA(G) with <chain> `--card N --no-other-retired-cards`: exit 0, and a note of Alice's kit holds "`--card` with card " and "`--no-other-retired-cards`" (the re-mint inputs) | P | FJF | fjf_create_dropped_seat_readded_refused | |
+| §5d | L22015 | "along each predecessor link, the first card whose predecessor no card given is" | S2: `--supersedes S --card N --no-other-addenda --no-other-retired-cards --replace @2 --word1 @2=J1 --keys @0=B0r0 @1=C1r0 @2=J2r2` (roles alice=creator:B, bob=heir:C, carol=cosigner:J) `--hot-cold-seed`: exit 0; A's command on S2 (`--role carol=cosigner:J` in place of `carol=cosigner:F`) with `--card S --no-other-retired-cards`: exit 1, stderr exactly AT90 for <dS> and <dN> (the walk goes past the live base card's own predecessor); with `--card N --no-other-retired-cards`: exit 1, stderr exactly "mr: card <dS2> names card <dS>, which was not given: give every card of this set with `--card`; if you did, it is not a later card of this set: ask the sender" (AT12, step 3); with `--card S --card N --no-other-retired-cards`: exit 0 | P | FJF | fjf_create_every_predecessor_given | |
+| §7 `mr create` | L26690 | "`--no-other-retired-cards` attests that every retired card of the chain is given with `--card`" | (flag row) `mr create --help` names `--no-other-retired-cards`; N's command with it: exit 2, clap's "the following required arguments were not provided"; A's command with it (N, the live base card, is the first card): exit 0, A's strings | F | FJF | fjf_create_flag_no_other_retired_cards | |
+
 ## Counts per phase
 
 | Phase | What | Rows | D | P | W | O | F | V | A | Gated rows (by gate) | of which new at `90ce628` or `9c0dc44` |
@@ -7129,7 +7158,8 @@ and D, tip 1,000,000 / 1,900,000,000).
 | **FX** | export per-shape epoch axis (build defect after J1) | **6** | 0 | 1 | 0 | 1 | 0 | 0 | 4 | — | 0 |
 | **FJ2** | fold J slice J2 build: roots on a later card (AT21, AT22, `--root-first-card`, `--root-letters`, T10), `--seat-map` on a later card, the successor command's J2 parts, AT18 whole, AT17's way out, the move check T21 (AT28, AT29, the rehearsal line), `mr child` on later cards, the heir check, AT32, the J2 pages | **75** | 0 | 37 | 0 | 34 | 3 | 1 | 0 | — | 0 |
 | **FJ3** | fold J slice J3 build: `mr lost-or-stolen` (its checks, what it computes, the triage AT36 to AT51, AT47, AT48, the older-epoch line), `member --for-spend` and the audited readers in card seats, the kit lines AT52, AT72, AT73, the destination rule, J3's pages | **189** | 0 | 47 | 3 | 126 | 9 | 1 | 3 | — | 0 |
-| **Total** |  | **3518** | 123 | 1399 | 144 | 879 | 250 | 229 | 494 | — | 14 |
+| **FJF** | Fable whole-diff fold J create I-1: every retired card on a successor chain (step 4b, AT90, `--no-other-retired-cards`) | **3** | 0 | 2 | 0 | 0 | 1 | 0 | 0 | — | 0 |
+| **Total** |  | **3521** | 123 | 1401 | 144 | 879 | 251 | 229 | 494 | — | 14 |
 
 **Fold I, phase FI-4** (spec §3 *Shapes*, §6 *Guardrails*; plan §3 FI-4, D3a, D9) adds 29 rows (P +9, W +3, O +9, A +8) in a new phase row FI-4: the Total 2,872 to **2,901**. It retires no row.
 
```

## Patch: mnemonic-toolkit (apply at `21011a9a`)

```diff toolkit.patch
diff --git i/docs/manual/src/40-cli-reference/45-mr.md w/docs/manual/src/40-cli-reference/45-mr.md
index 79c91390..ee01c693 100644
--- i/docs/manual/src/40-cli-reference/45-mr.md
+++ w/docs/manual/src/40-cli-reference/45-mr.md
@@ -2777,6 +2777,7 @@ mr create [OPTIONS] [template]
 | `--replace <@i>` | A seat the successor replaces, in card seats (repeatable; only with `--supersedes`) |
 | `--card <mr1>` | Another card of the chain: each addendum of the live base card and any retired card (repeatable; one card per value, a chunked card's strings in one value separated by spaces) |
 | `--no-other-addenda` | Attest that the live base card has no addendum (required when no `--card` is an addendum of it) |
+| `--no-other-retired-cards` | Attest that every retired card of the chain is given with `--card` (required when the live base card is a successor) |
 | `--root <->` | A root, typed at its prompt (fold I, spec §7 `create`): give `-` once per root; its words or ms1 string go on stdin, never an argument |
 | `--root-label-set-id` | Put the card's set id on every root plate's label (T24; only with `--root -`) |
 | `--root-first-card` | Confirm that this `--root` run is the root's first card on this network, or a re-run at that card's sitting. A statement, not a check. Confirming it falsely gives every seed the root made before to the new set again: a departed or stolen holder's letter is then a key to the new set |
@@ -5675,7 +5676,8 @@ if a root made any seed of this set, add `--root-letters` with the letters from
 The command is the successor command, its parts joined by one space:
 `mr create --supersedes <card strings> <chain flags>` (the live base card's strings; `--card` with each
 other card given, the positional card included when it is not the live base card, then
-`--no-other-addenda` when none is an addendum of the live base card), then `--network <net>`
+`--no-other-addenda` when none is an addendum of the live base card, then
+`--no-other-retired-cards` when the live base card is a successor), then `--network <net>`
 off main; `--root-letters <list>` when the run was given `--root-letters`; on a room
 successor `--room 16`; per seat `@<i>` of \<R\> but `@<h>`,
 `--replace @<i> --keys @<i>=KEY --word1 @<i>=WORD1`;
@@ -5986,7 +5988,8 @@ engrave its ms1 plate. 2. Export the new seed's key at the seat's
 path: run `mr create --addendum-to` without it, and it prints the
 path. 3. Run `mr create --addendum-to` with every other card of this
 set as `--card`, and `--no-other-addenda` when none of them is an
-addendum of the live card, the new
+addendum of the live card, `--no-other-retired-cards` when the live
+card replaced an earlier card, the new
 person in a role and, if a root made any seed of this set,
 `--root-letters` with the letters from every line "root … made
 letters …" in the kit notes of this set's cards (the first card's,
```
