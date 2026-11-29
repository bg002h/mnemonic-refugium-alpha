# Fold J Fable fix r1: decision and exact fix text for I-1

Author: Opus, effort medium, 2026-10-18. Brief:
`coordinator/briefs/whole-diff-fold-j-fable-fix-r1-fixtext.md`. Input:
`whole-diff-fold-j-fable-fix-r1.md` I-1 and M-1 (persisted in
`1d55e126`). Measured in a detached worktree at `1d55e126`
(`review-fj-fix2`, removed) and a detached toolkit worktree at
`897a1ce5` (`review-fj-fix2-tk`, removed).

## Decision

Decided: the reviewer's fix, as proposed. When the live base card is a
successor and, following the predecessor links from it, a card names a
predecessor that no given card is, AT47 prints "next:" and then the new
no-command text `lost_text::at47_retired_missing`, and nothing else. The
walk in `succ.rs` is the same as `create`'s step 4b walk
(`chainrun.rs`). Measured: it compiles, closes the I (probe 1 now
prints the text and no command; with the predecessor given, the
printed command fills and runs, exit 0), and breaks no other printed
command (nextest green, `fj3_at47_*` unchanged).

One addition to the reviewer's text: the row also covers a two-step
chain (N → S → S2, given S2 and S but not N). The line names S and N,
so the walk goes past the live base card's own predecessor. Without
that leg, the mutation "check only the first predecessor" survived
(measured).

The other places that print `--no-other-retired-cards` (grep of
`crates/*/src`) do not have the defect:
- `create/chainrun.rs` step 7 `ChainCmdHead` (AT18, AT21, AT80, AT81,
  AT83): reached only after step 4b passed, so every predecessor is
  given.
- `kits.rs` re-mint note: copies the run's own flag, after step 4b.
- `chain_text.rs` AT6 retired form: a remedy with a condition ("once
  every retired card of its chain is given with `--card`").
- `chain_text.rs` step 4b usage text and AT90: refusals, not commands.
- `fold_j_pages.in` "Adding a person" step 3: an instruction with a
  condition.
- `upgrade.rs`: `false`.

`lost_or_stolen/succ.rs` is the only constructor that builds the flag
from cards no walk has checked. Second effect (letters and rounds over
an incomplete chain): closed by the same early return, since AT47's
letters and AT76 are computed after the walk.

M-1 is not fixed. Its deferral text is below.

## What changes (summary; the patches below are the exact text)

mnemonic-refugium (7 files, 140+ / 6-):
- `crates/mr-codec/src/lost_text.rs`: `at47_retired_missing(d, p)`.
- `crates/mr-cli/src/lost_or_stolen/succ.rs`: `at47` walks the
  predecessor links from the live base card before its lines. A missing
  one pushes the text and returns.
- `design/SPEC_refugium_mr1.md`: §5f *AT47*, *When no command can be
  printed*, gains the form. The §5d composition rule, <card strings>
  and <chain flags>, gains the no-command sentence. Both are tagged
  "plan-owned erratum, fold J Fable fix r1 I-1".
- `design/TRACE_mr_v0_1.md`: the FJF preamble names the new file. New
  row `fjf_at47_retired_missing` (P, FJF; quote "a card names a
  predecessor no card given is", L23861). FJF count 3 → 4 (P 2 → 3),
  Total 3521 → 3522 (P 1401 → 1402).
- Tests: new `crates/mr-cli/tests/fjf_lost.rs` (1 row) and its
  `#[path]` line in `tests/all.rs` after `fjf_create`.
  `fj3_common::s_is_at47_line` recognises the new line, so the "nothing
  else" check sees it.
- No quote-allowlist change (0 new, 0 stale). No FOLLOWUPS
  `owed-to-build` entry: the erratum is built in the same commit.

mnemonic-toolkit (`docs/manual/src/40-cli-reference/45-mr.md`, 7+ /
1-): in AT47's no-command list, "the third when …", plus its text
block.

## Ordered edits for the implementer

Apply the two patches below exactly. Do not use judgement.

1. FOLLOWUPS: on the `reports/fold-j-fable` code branch, PR #101 (head
   after this report), append the entry under "FOLLOWUPS text" to the
   end of `design/FOLLOWUPS.md` verbatim. Commit that file alone
   (commit 1, message below).
2. Apply the mnemonic-refugium patch:
   ```
   awk '/^```diff mr\.patch$/{f=1;next} f&&/^```$/{f=0} f' design/agent-reports/whole-diff-fold-j-fable-fix-r1-fixtext.md > ../mr-fjf-r1.patch
   git apply --check ../mr-fjf-r1.patch && git apply ../mr-fjf-r1.patch
   ```
   The patch is against `1d55e126`. `git apply --check` prints nothing
   and exits 0 (measured on a clean `1d55e126`). Commit 1 touches only
   FOLLOWUPS, so the patch still applies after it. Then run the gate and
   make commit 2.
3. Toolkit, worktree `mt-mr-fold-j-fable-manual` (branch
   `build/mr-fold-j-fable-manual`, `897a1ce5`):
   ```
   awk '/^```diff toolkit\.patch$/{f=1;next} f&&/^```$/{f=0} f' <this report> > ../tk-fjf-r1.patch
   git apply --check ../tk-fjf-r1.patch && git apply ../tk-fjf-r1.patch
   ```
   Then commit with the toolkit message below.

## Commands and expected output (all measured here)

mnemonic-refugium, PATH
`$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH`,
`MR_REQUIRE_TOOLS=1`. Capture each run to a file once:

| command | expected (measured) |
|---|---|
| `cargo nextest run --locked --no-fail-fast > nt.log 2>&1` | exit 0; `Summary … 4207 tests run: 4207 passed, 34 skipped` (base 4206 + 1) |
| `cargo nextest run --locked -E 'test(/(^\|::)fjf_at47_retired_missing$/)'` | `1 test run: 1 passed` |
| `cargo nextest run --locked -E 'test(/(^\|::)fjf_/)'` | 4 rows (TRACE FJF: 4) |
| `cargo test --locked --doc` | exit 0 |
| `cargo fmt --check` | exit 0, no output |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| `bash ci/repro/vendor-freshness.sh` | exit 0, "vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded." |
| `python3 scripts/trace-quote-check.py` | exit 0, "4145 rows with a Quote column: 3524 quote spec text, 621 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed" |
| `python3 scripts/test_trace_quote_check.py` | `OK` |

The reviewer's probe 1 (`mr lost-or-stolen <HN1 strings> ms1@1 --held
@0 --network testnet …`), now covered by the new row's first leg: exit
0. After "next:" there is exactly one line, "card <dHN1> replaced card
<dHN>, which is not given: give card <dHN>, each addendum of it and
every other card of this set with `--card`, and run again for the
successor's command", and no `mr create` on stdout. Run as that line
says (HN1 with `--card HN`), the run prints the command with `--card
<HN> … --no-other-retired-cards`. Filled, that command exits 0 ("seat
@1: letter A replaces D, round 1: a new seed (seed replacement)"). The
reviewer's probe 2 (RD alone) takes the same code path; it was not run
separately.

Toolkit: CI's `manual` job steps, run locally in a detached worktree at
`897a1ce5` plus the patch. PATH has `/scratch/cache/ci-tools/bin` first
(mk 0.13.0, md 0.20.3, ms 0.20.1). `MR_BIN` is the patched
`review-fj-fix2/target/debug/mr` (`mr 0.1.0-dev (1d55e126-dirty)`):

| command | expected (measured) |
|---|---|
| `bash ci/doc-gate-guard.test.sh` | `88 passed, 0 failed` |
| `cargo build --bin mnemonic` | exit 0 |
| `cd docs/manual && make audit MNEMONIC_BIN=$PWD/../../target/debug/mnemonic MD_BIN=md MS_BIN=ms MK_BIN=/scratch/cache/ci-tools/bin/mk MR_BIN=<patched mr> FIXTURES_DIR=$PWD/../../crates/mnemonic-toolkit/tests/fixtures/wallet_import` | exit 0: `[lint] OK`, `[verify-examples] OK (62 transcripts pass)`, "OK anchor-check: 9 danglers in current run match baseline" |
| `MNEMONIC_BIN=… MD_BIN=md MS_BIN=ms MK_BIN=/scratch/cache/ci-tools/bin/mk MR_BIN=<patched mr> bash ci/doc-flag-lint.test.sh` | `12 passed, 0 failed` |
| `make pdf MERMAID_FILTER=skip`, `make html MERMAID_FILTER=skip` | exit 0, both |

No flag changes, so the toolkit edit is text only (lockstep with the
new printed text).

## Mutation results (each applied to `succ.rs`, the row run, then reverted)

| mutation | `fjf_at47_retired_missing` |
|---|---|
| M1 no walk (`for _ in 0..0`) | FAIL (block holds the command lines, not the text) |
| M2 walk checks only the live base card's own predecessor (`Some(_) => break`) | FAIL (S2 leg); before the S2 leg was added it PASSED, so that leg is needed |

## New row's full source

`crates/mr-cli/tests/fjf_lost.rs` is the new file in the patch below
(its `+` lines, whole).

## FOLLOWUPS text (commit 1; append to `design/FOLLOWUPS.md` verbatim)

```

### `mr-fold-j-fable-fix-r1-deferred-minors` — fold J Fable fix r1 review: the Minor, deferred

- **Surfaced:** 2026-10-18, the review of the fold J Fable whole-diff fix (`design/agent-reports/whole-diff-fold-j-fable-fix-r1.md`, persisted in `1d55e126`; 0 C / 1 I / 1 M / 0 N). Its Important (I-1) is folded by the commit `fix: fold J Fable fix r1 (0 C / 1 I)`; this is not.
- **What:** M-1: kits made by the master build between PR #100 (`cae95c26`) and the fold J Fable fix list the re-mint inputs without `--no-other-retired-cards` for a card whose live base card is a successor. Re-minting from that list is now refused as usage (exit 2) with the step 4b text, which names the flag and the cards to add. It fails closed. Conditions: (a) a kit made with that pre-fix master build; (b) a chain whose live base card is a successor. No real holder has such a kit before v1 (test seeds are signet only). A release-notes line can cover it if wanted.
- **Why deferred:** Minors are not fixed in the same PR (owner 2026-10-06 21:25 UTC). It fails closed, and the refusal names its remedy.
- **Owning phase:** later; post fold J.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`
```

## Commit messages

Commit 1 (mnemonic-refugium, `design/FOLLOWUPS.md` alone):

```
FOLLOWUPS: defer fold J Fable fix r1's Minor

M-1 of whole-diff-fold-j-fable-fix-r1.md (1d55e126): pre-fix master
kits' re-mint inputs lack --no-other-retired-cards and are refused at
step 4b (fails closed). One deferred-minor entry, owner "later; post
fold J". Not fixed in this PR (owner 2026-10-06 21:25 UTC).
```

Commit 2 (mnemonic-refugium, the patch). Fill the gate lines from the
implementer's own captured logs, which must match the table above:

```
fix: fold J Fable fix r1 (0 C / 1 I)

I-1 (whole-diff-fold-j-fable-fix-r1.md, 1d55e126): AT47 printed
--no-other-retired-cards when the live base card is a successor,
even with its predecessor not given, so the printed command failed
AT90 (exit 1). Its letters and rounds were also read from an
incomplete chain. Plan-owned erratum (decision and text:
whole-diff-fold-j-fable-fix-r1-fixtext.md): AT47 walks the
predecessor links from the live base card, as create's step 4b does,
and when one is missing it prints the no-command text "card <d>
replaced card <p>, which is not given: …" and nothing else. Spec §5f
AT47 and the §5d composition rule say so. TRACE: FJF row
fjf_at47_retired_missing (fjf_lost.rs); FJF 4, Total 3522; no
allowlist change.

Gate (1d55e126 + this commit):
- cargo nextest run --locked: 4207 tests run: 4207 passed, 34 skipped
- fjf_at47_retired_missing by exact name: 1 test run: 1 passed
- cargo test --locked --doc: ok
- cargo fmt --check: clean
- cargo clippy --locked --all-targets -- -D warnings: clean
- bash ci/repro/vendor-freshness.sh: OK
- python3 scripts/trace-quote-check.py: 0 new, 0 stale, 0 unparsed
- mutations M1, M2 each fail the row (fixtext report)
```

Toolkit commit (branch `build/mr-fold-j-fable-manual`):

```
manual: mr lost-or-stolen AT47 retired-card text (fold J Fable fix r1)

Lockstep with mnemonic-refugium's fix for the fold J Fable fix r1
I-1: AT47's no-command list gains the form for a predecessor of the
live base card that is not given.

Gate (manual job steps, local; MK_BIN mk 0.13.0 pinned, MR_BIN the
patched mr): doc-gate-guard.test.sh 88 passed; make audit OK (lint OK,
verify-examples 62 pass, anchor-check OK); doc-flag-lint.test.sh 12
passed; make pdf and make html built.
```

## Patch: mnemonic-refugium (apply at `1d55e126`)

```diff mr.patch
diff --git a/crates/mr-cli/src/lost_or_stolen/succ.rs b/crates/mr-cli/src/lost_or_stolen/succ.rs
index e34e4ab7..1012e1af 100644
--- a/crates/mr-cli/src/lost_or_stolen/succ.rs
+++ b/crates/mr-cli/src/lost_or_stolen/succ.rs
@@ -42,8 +42,26 @@ pub(crate) fn at47(run: &Run, out: &mut Out) {
         }
         return;
     };
-    let input = run.input();
     let cards = &run.cards;
+    // The live base card's predecessors, each given (§5d step 4b; fold J
+    // Fable fix r1 I-1): a missing one prints no command.
+    let mut i = base;
+    for _ in 0..cards.len() {
+        let Some(CardLink::Successor { pred_digest, .. }) = cards[i].header.link else {
+            break;
+        };
+        match run.chain.link_of(i) {
+            Some(j) => i = j,
+            None => {
+                out.push(lost_text::at47_retired_missing(
+                    &cards[i].digest().to_hex(),
+                    &bitcoin::hex::DisplayHex::to_lower_hex_string(&pred_digest[..]),
+                ));
+                return;
+            }
+        }
+    }
+    let input = run.input();
     let live = &cards[base];
     let next_seat = run.chain.next_seat();
     let letter_at = |i: u8| a.live_letter(&input, i);
diff --git a/crates/mr-cli/tests/all.rs b/crates/mr-cli/tests/all.rs
index 7b400104..810e7eb7 100644
--- a/crates/mr-cli/tests/all.rs
+++ b/crates/mr-cli/tests/all.rs
@@ -92,6 +92,8 @@ mod fj3_member;
 mod fj3_pages;
 #[path = "fjf_create.rs"]
 mod fjf_create;
+#[path = "fjf_lost.rs"]
+mod fjf_lost;
 #[path = "flag_coverage.rs"]
 mod flag_coverage;
 #[path = "fx_export_epoch_axis.rs"]
diff --git a/crates/mr-cli/tests/fj3_common/mod.rs b/crates/mr-cli/tests/fj3_common/mod.rs
index 3cb6b4e1..9b9f526d 100644
--- a/crates/mr-cli/tests/fj3_common/mod.rs
+++ b/crates/mr-cli/tests/fj3_common/mod.rs
@@ -903,6 +903,9 @@ pub fn s_is_at47_line(l: &str) -> bool {
                 || l.contains(": export its key at ")
                 || l.contains(" is the hot seat")))
         || (l.starts_with("card ") && l.contains(" is an addendum of set "))
+        || (l.starts_with("card ")
+            && l.contains(" replaced card ")
+            && l.contains(", which is not given: "))
 }
 
 /// Rows `fj3_at47_*` (section S): AT47's block, the lines after stdout's
diff --git a/crates/mr-cli/tests/fjf_lost.rs b/crates/mr-cli/tests/fjf_lost.rs
new file mode 100644
index 00000000..6159fa22
--- /dev/null
+++ b/crates/mr-cli/tests/fjf_lost.rs
@@ -0,0 +1,88 @@
+//! Fable whole-diff review of fold J, fix r1, I-1 (plan-owned erratum):
+//! AT47 prints no command when a predecessor of the live base card is not
+//! given (spec §5f *AT47*, *When no command can be printed*; §5d step 4b).
+
+use crate::fj1_common::*;
+use crate::fj2_common::printed_value;
+use crate::fj3_common::*;
+
+#[test]
+fn fjf_at47_retired_missing() {
+    // TRACE: HN1 alone, `ms1@1 --held @0`: after "next:" exactly the
+    // retired-missing line, no `mr create`; HN1 with `--card <HN>`: the
+    // command, with `--card <HN>`, and it runs as printed (filled: exit 0);
+    // S2 with `--card S`, N not given: the line names S and N.
+    let hn = hn();
+    let hn1 = hn1(&hn);
+    let o = los_on(&[&hn1], "ms1@1 --held @0");
+    exit(&o, 0);
+    s_block_is(
+        &o,
+        &[format!(
+            "card {} replaced card {}, which is not given: give card {}, each addendum of it and every other card of this set with `--card`, and run again for the successor's command",
+            hn1.digest, hn.digest, hn.digest
+        )],
+    );
+    lacks(&out(&o), "mr create");
+    let o = los_on(&[&hn1, &hn], "ms1@1 --held @0");
+    exit(&o, 0);
+    holds(
+        &s_command_line(&o),
+        &format!("--card {} ", printed_value(&hn)),
+    );
+    let mut pre = s(&["--keys"]);
+    pre.push(key('B', 0, 0));
+    pre.push(format!("@2={}", record_at(&child(&seed('B', 0), 1), 2, 1)));
+    pre.extend(s(&["--seeds", &words('B', 0)]));
+    let made = s_run(
+        &s_fill(
+            &s_command(&o),
+            &[(1, arec(1, 1))],
+            &[(1, aword1(1))],
+            "",
+            &s_rest(&pre, &["alice=creator:B,A", "bob=heir:A"], &[]),
+        ),
+        DEVICE,
+    );
+    exit(&made, 0);
+    has_line(
+        &out(&made),
+        "seat @1: letter A replaces D, round 1: a new seed (seed replacement)",
+    );
+    // The walk goes past the live base card's own predecessor: N → S →
+    // S2 (as `fjf_create_every_predecessor_given`), S2 with `--card S`, N
+    // not given: the line names S and N.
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
+    let o = los_on(&[&s2, &s1], "ms1@2 --held @0");
+    exit(&o, 0);
+    s_block_is(
+        &o,
+        &[format!(
+            "card {} replaced card {}, which is not given: give card {}, each addendum of it and every other card of this set with `--card`, and run again for the successor's command",
+            s1.digest, n.digest, n.digest
+        )],
+    );
+    lacks(&out(&o), "mr create");
+}
diff --git a/crates/mr-codec/src/lost_text.rs b/crates/mr-codec/src/lost_text.rs
index 3371d835..5a6d390b 100644
--- a/crates/mr-codec/src/lost_text.rs
+++ b/crates/mr-codec/src/lost_text.rs
@@ -783,6 +783,15 @@ pub fn at47_addendum_alone(d: &str, parent_set_id: &str) -> String {
     )
 }
 
+/// §5f *AT47*, *When no command can be printed*: card `d` on the live
+/// base card's predecessor links names predecessor `p`, not given (§5d
+/// step 4b, AT90; fold J Fable fix r1 I-1).
+pub fn at47_retired_missing(d: &str, p: &str) -> String {
+    format!(
+        "card {d} replaced card {p}, which is not given: give card {p}, each addendum of it and every other card of this set with `--card`, and run again for the successor's command"
+    )
+}
+
 // ---- step H: AT48, the older-epoch line and "E and S" ----
 
 /// §5f *The triage, in this order* (its preamble): a shape as \<shape\>,
diff --git a/design/SPEC_refugium_mr1.md b/design/SPEC_refugium_mr1.md
index 9b8b4011..3fad0a4b 100644
--- a/design/SPEC_refugium_mr1.md
+++ b/design/SPEC_refugium_mr1.md
@@ -21577,7 +21577,10 @@ stands only for what "What "…" stands for" lists.
     `--no-other-retired-cards` when the live base card is a successor
     (plan-owned erratum, Fable whole-diff fold J create I-1: step 4b requires it then). When the cards given do not name one live base card, the row
     prints no command; it prints AT12's not-linked text or AT7 in its
-    place.
+    place. When a predecessor of the live base card is not given (§5d
+    step 4b), the row prints no command (AT47: §5f *When no command can
+    be printed*; a `create` run has refused at step 4b before it); plan-owned
+    erratum, fold J Fable fix r1 I-1.
   - **<R>, the replaced seats**, given by the row that prints the
     command (J2's and J3's rows define theirs); in AT80, AT81 and AT83,
     the run's own `--replace` seats, with `@<h>` added for AT83.
@@ -23853,7 +23856,14 @@ AT46's destroyed form, AT51) the same words. <ids> are display ids, as
   "next:" and then "card <d> is an addendum of set <parent set id>: a
   successor replaces its base card's seats too: give the base card and
   every other card of this set with `--card`, and run again for the
-  successor's command", and nothing else (review r1 I-4).
+  successor's command", and nothing else (review r1 I-4). When the live
+  base card is a successor and, following the predecessor links from
+  it, a card names a predecessor no card given is (plan-owned erratum,
+  fold J Fable fix r1 I-1; §5d step 4b, AT90), AT47 prints "next:" and
+  then "card <d> replaced card <p>, which is not given: give card <p>,
+  each addendum of it and every other card of this set with `--card`,
+  and run again for the successor's command", <d> that card, <p> the
+  predecessor digest it names, and nothing else.
 
 **AT48, a compromised shape the runner cannot sweep in full now**
 (owner, walk J-A8; review r1 N1; review r8 M-3, its AT48 half; J3-OPEN
diff --git a/design/TRACE_mr_v0_1.md b/design/TRACE_mr_v0_1.md
index c4136bca..277a4395 100644
--- a/design/TRACE_mr_v0_1.md
+++ b/design/TRACE_mr_v0_1.md
@@ -7095,7 +7095,10 @@ I-1). The plan-owned erratum (§5d *What `create` checks, in order*, step
 card on a chain whose live base card is a successor; decision and fix
 text `agent-reports/whole-diff-fold-j-fable-fixtext.md`. Phase **FJF**;
 CLI rows in `crates/mr-cli/tests/fjf_create.rs`, fixtures J1's (N, S
-and the keys of `fj1_common`). **RD**: `--supersedes N
+and the keys of `fj1_common`); fix r1 I-1's row (AT47 with a
+predecessor not given, `agent-reports/whole-diff-fold-j-fable-fix-r1.md`,
+fix text `agent-reports/whole-diff-fold-j-fable-fix-r1-fixtext.md`) in
+`crates/mr-cli/tests/fjf_lost.rs`, fixtures HN and HN1 (`fj1_common`). **RD**: `--supersedes N
 --no-other-addenda --room 16 --shapes <wsh(multi(2,@0,@1))> --keys
 @0=B0r1 @1=C1r1 --role alice=creator:B --role bob=heir:C
 --hot-cold-seed` (seat @2, seed F, dropped). **RDA(L)**: `--addendum-to
@@ -7111,6 +7114,7 @@ RD --no-other-addenda <chain> --shapes <wsh(multi(2,@0,@2))> --word1
 | §5d | L22026 | "replaced card <p>, which is not given: give card <p> with `--card`, and each addendum of it" | (the review's probe) RDA(F), <chain> empty: exit 2, stderr exactly "mr: `--addendum-to`: card <dRD> replaced an earlier card, so this run needs every retired card of its chain with `--card` (each card it replaced, directly or through other successors, and each addendum of those), then `--no-other-retired-cards`: fresh letters and the rounds of new seats are read from every card of the chain"; <chain> `--no-other-retired-cards`: exit 1, stderr exactly "mr: card <dRD> replaced card <dN>, which is not given: give card <dN> with `--card`, and each addendum of it; `--no-other-retired-cards` says every retired card of this chain is given", no card; run as it says, <chain> `--card N --no-other-retired-cards`: exit 1, stderr holds "mr: seed letter F at seat @2 is already used by card <dN> given to this run: a letter is never reused within a chain while its plates are kept. Make a new seed at a free letter. " (AT15), no card; RD2 (a room successor that adds a seat), the same three runs: the same texts with `--supersedes` in the first; RDA(G) with <chain> `--card N --no-other-retired-cards`: exit 0, and a note of Alice's kit holds "`--card` with card " and "`--no-other-retired-cards`" (the re-mint inputs) | P | FJF | fjf_create_dropped_seat_readded_refused | |
 | §5d | L22015 | "along each predecessor link, the first card whose predecessor no card given is" | S2: `--supersedes S --card N --no-other-addenda --no-other-retired-cards --replace @2 --word1 @2=J1 --keys @0=B0r0 @1=C1r0 @2=J2r2` (roles alice=creator:B, bob=heir:C, carol=cosigner:J) `--hot-cold-seed`: exit 0; A's command on S2 (`--role carol=cosigner:J` in place of `carol=cosigner:F`) with `--card S --no-other-retired-cards`: exit 1, stderr exactly AT90 for <dS> and <dN> (the walk goes past the live base card's own predecessor); with `--card N --no-other-retired-cards`: exit 1, stderr exactly "mr: card <dS2> names card <dS>, which was not given: give every card of this set with `--card`; if you did, it is not a later card of this set: ask the sender" (AT12, step 3); with `--card S --card N --no-other-retired-cards`: exit 0 | P | FJF | fjf_create_every_predecessor_given | |
 | §7 `mr create` | L26690 | "`--no-other-retired-cards` attests that every retired card of the chain is given with `--card`" | (flag row) `mr create --help` names `--no-other-retired-cards`; N's command with it: exit 2, clap's "the following required arguments were not provided"; A's command with it (N, the live base card, is the first card): exit 0, A's strings | F | FJF | fjf_create_flag_no_other_retired_cards | |
+| §5f *AT47* | L23861 | "a card names a predecessor no card given is" | (fold J Fable fix r1 I-1, the review's probe 1) HN1 alone, `ms1@1 --held @0`: exit 0; after "next:" exactly one AT47 line, "card <dHN1> replaced card <dHN>, which is not given: give card <dHN>, each addendum of it and every other card of this set with `--card`, and run again for the successor's command", and no "mr create" on stdout; HN1 with `--card HN`: exit 0, the command line holds "--card <HN's strings> ", and filled (`--keys @1=A1r1`, `--word1 @1=A1`; "…" `--keys @0=B0r0 @2=<X1 at @2, round 1> --seeds B --role alice=creator:B,A --role bob=heir:A --no-other-cards-on-these-paths` and the tip) it exits 0 with "seat @1: letter A replaces D, round 1: a new seed (seed replacement)"; S2 (`fjf_create_every_predecessor_given`'s) with `--card S`, N not given, `ms1@2 --held @0`: exit 0, the AT47 line exactly for <dS> and <dN> (the walk goes past the live base card's own predecessor), no "mr create" | P | FJF | fjf_at47_retired_missing | |
 
 ## Counts per phase
 
@@ -7158,8 +7162,8 @@ RD --no-other-addenda <chain> --shapes <wsh(multi(2,@0,@2))> --word1
 | **FX** | export per-shape epoch axis (build defect after J1) | **6** | 0 | 1 | 0 | 1 | 0 | 0 | 4 | — | 0 |
 | **FJ2** | fold J slice J2 build: roots on a later card (AT21, AT22, `--root-first-card`, `--root-letters`, T10), `--seat-map` on a later card, the successor command's J2 parts, AT18 whole, AT17's way out, the move check T21 (AT28, AT29, the rehearsal line), `mr child` on later cards, the heir check, AT32, the J2 pages | **75** | 0 | 37 | 0 | 34 | 3 | 1 | 0 | — | 0 |
 | **FJ3** | fold J slice J3 build: `mr lost-or-stolen` (its checks, what it computes, the triage AT36 to AT51, AT47, AT48, the older-epoch line), `member --for-spend` and the audited readers in card seats, the kit lines AT52, AT72, AT73, the destination rule, J3's pages | **189** | 0 | 47 | 3 | 126 | 9 | 1 | 3 | — | 0 |
-| **FJF** | Fable whole-diff fold J create I-1: every retired card on a successor chain (step 4b, AT90, `--no-other-retired-cards`) | **3** | 0 | 2 | 0 | 0 | 1 | 0 | 0 | — | 0 |
-| **Total** |  | **3521** | 123 | 1401 | 144 | 879 | 251 | 229 | 494 | — | 14 |
+| **FJF** | Fable whole-diff fold J create I-1: every retired card on a successor chain (step 4b, AT90, `--no-other-retired-cards`); fix r1 I-1: AT47 with a predecessor not given | **4** | 0 | 3 | 0 | 0 | 1 | 0 | 0 | — | 0 |
+| **Total** |  | **3522** | 123 | 1402 | 144 | 879 | 251 | 229 | 494 | — | 14 |
 
 **Fold I, phase FI-4** (spec §3 *Shapes*, §6 *Guardrails*; plan §3 FI-4, D3a, D9) adds 29 rows (P +9, W +3, O +9, A +8) in a new phase row FI-4: the Total 2,872 to **2,901**. It retires no row.
 
```

## Patch: mnemonic-toolkit (apply at `897a1ce5`)

```diff toolkit.patch
diff --git a/docs/manual/src/40-cli-reference/45-mr.md b/docs/manual/src/40-cli-reference/45-mr.md
index ee01c693..b2e28712 100644
--- a/docs/manual/src/40-cli-reference/45-mr.md
+++ b/docs/manual/src/40-cli-reference/45-mr.md
@@ -5704,7 +5704,9 @@ Or, to give seats <list> a new root's children instead of ordinary seeds (one ne
 When no command can be printed, AT47 prints `next:` and then one text, and nothing else: AT7's
 text, unprefixed, when the cards given name two live base cards; the first below when a
 chain-wide check (check 3) warned; the second when the positional card is an addendum whose
-base card is not given:
+base card is not given; the third when the live base card is a successor and, following the
+predecessor links from it, a card names a predecessor no card given is (\<d\> that card,
+\<p\> the predecessor digest it names):
 
 ```text
 this chain fails a chain-wide check (above): no successor can absorb it; start a new seed set, giving every card of this set as `--sibling`: see `mr procedure a-new-set-when-letters-run-out`
@@ -5714,6 +5716,10 @@ this chain fails a chain-wide check (above): no successor can absorb it; start a
 card <d> is an addendum of set <parent set id>: a successor replaces its base card's seats too: give the base card and every other card of this set with `--card`, and run again for the successor's command
 ```
 
+```text
+card <d> replaced card <p>, which is not given: give card <p>, each addendum of it and every other card of this set with `--card`, and run again for the successor's command
+```
+
 **AT48**, whether or not \<R\> is empty: for each compromised shape, in the sweep order, on
 which the seats you hold (\<U\>, from `--held`) have no opening that is now, one line: the
 first text when \<U\>'s opening on it is now to old deposits (a time lock: "older than \<d\>
```
