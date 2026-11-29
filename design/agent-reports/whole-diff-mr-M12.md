# Whole-diff review: M12 (`mr export`)

- **Repo:** `/home/claude/refugium-build`, branch `claude/project-thread-o0042a` at `653cf12`
- **Diff reviewed:** `git diff 9313f4d..653cf12 -- . ':!.github'` (the `.github` change is a separate PR merge, out of scope), plus mnemonic-toolkit `git diff b34d6a9..36d635f`
- **Spec:** `5db27b2`; errata E1-E45 binding, E46 judged below
- **Reviewer:** independent adversarial whole-diff reviewer, 2026-09-29. No source file was modified. Probes were throw-away integration tests (`crates/mr-cli/tests/zz_review_probe*.rs`, built on the M11/M12 fixture helpers), run once each and deleted before the gates ran; their outputs sat in the session scratchpad. `target/` was reused in the repo; no `--release`, nothing built under `/tmp`.

## Verdict

**RED: 1 Critical, 4 Important, 7 Minor, 6 Nit.**

- Most of `export` is right:
  - the windows and ranges, and the batching;
  - the Core rescan objects;
  - the h-form descriptors, all 1,064 of which carry valid checksums;
  - address equivalence with `mr address`;
  - (a0) and keyed seats, and the child checks.
- The gates pass, and the TRACE count is honest: 109 of 109.
- One enumeration bug makes `export` emit the **wrong** seating and drop the right one, and it does so silently. It needs:
  - a card without a Fingerprints TLV;
  - a letter that fills two or more seats;
  - plates for those seats, and a given seed of that letter that disagrees with them.

  An heir who holds every correct plate, and even the correct seed, gets only a descriptor that cannot find the funds. That is the Critical. The spec's recovery promise is the thing M12 exists to keep, so the verdict is RED until C-1 is fixed with a row.
- The Important findings are local and fixable:
  - I-1: the heir file under `--history`;
  - I-2: the `--history` continuation command drops the target;
  - I-3: a `--heir-file` narrowed by `--next` under a full header;
  - I-4: `--next` repetition is refused, contrary to the spec and not recorded in E46.

## Gates

Each gate ran once, with its output captured to a file. nextest is not installed, so the test gate is the CLAUDE.md fallback.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0: **1,153 passed**, 0 failed, 1 ignored (matches the TRACE build log) |
| `cargo test --locked --doc` | 1 passed |
| `cargo fmt --check` | clean |
| `cargo clippy --locked --all-targets -- -D warnings` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | clean |
| `bash ci/repro/vendor-freshness.sh` | OK: md-codec 433 files and miniscript 98 files grounded |
| M12 TRACE rows by exact name (`cargo test --locked --workspace -- --exact <109 names>`) | **109 matched, 109 ok**, 0 failed. See the note below the table |
| toolkit `tests/lint.sh` | not run: it needs `SRC_DIR` and all four sibling binaries. `--help` was compared with the chapter by hand (see §Manual) |

**How the 109 were counted.** There are 107 phase-column rows, plus `m12_export_flag_seeds` and `m12_export_flag_child`, whose rows contain an escaped `\|`. Every name is defined exactly once, as a `#[test]` without `#[ignore]`. Per file:

| File | Rows |
|---|---|
| scan | 42 |
| history | 6 |
| seating | 20 |
| bundle | 28 |
| heir | 7 |
| keyed | 6 |

## Critical

### C-1: `Seating::enumerate` drops the plates' seating (and the right seed's) when one letter fills several plated seats, so export emits only the wrong descriptor

**Where:** `crates/mr-codec/src/seating.rs:567-660` (`enumerate`), in three places:
- the grouping of seats by equal candidate-label lists (`:581-590`);
- the plate option, offered only on the `if let [one] = seats[..]` branch (`:608-623`);
- the class path (`:625-655`), which fills every seat of the group from the candidates and never offers the rule's fill.

**Mechanism.**
1. Seating puts the plate at each seat, then, for each seed of the seat's letter that disagrees with it, pushes a candidate `seed n (fp)` and a per-seat factor "seat i: its plate or a seed". This is at `:1441-1476`.
2. When the letter fills two seats, both seats get the identical candidate list `[seed n (fp)]`.
3. `enumerate` groups them, and because the group has more than one seat, it takes the class path.
4. Without a Fingerprints TLV that is one class, so every enumeration seats the disagreeing seed at both seats. The plates' seating, which the rule printed, is never emitted.
5. The count still says 2 × 2 = 4.

**Probe.**
- Card: `HOT` = `wsh(or_d(multi(2,@0,@1,@2),and_v(v:pkh(@3),older(144))))`, testnet, no Fingerprints TLV, letters `[A,B,C,A]` (seed A at @0 and @3).
- Inputs:
  - all four correct plates;
  - `--seeds <the correct A>,<another letter-A seed>`;
  - `--epochs 0..0 --no-child-discovery`.
- Output:
  - `rule: @0=plate 1, @1=plate 2, @2=plate 3, @3=plate 4`;
  - `seatings: 4: 8 descriptors …`;
  - then **2 descriptors, one unlabelled seating**, which is the wrong seed at @0 and @3.
- The plates-only run's descriptor is **not** among them: `correct_emitted=false`. That holds with `--try-seatings` too.
- Giving only the stranger seed with the four plates behaves the same. The `--try-seatings` label reads `seating 1 of 1: @0=seed 1 (b6bdcb74), …, @3=seed 1 (b6bdcb74)`.

**Failure scenario.**
- An heir holds the card and every plate. They also hand `export` all the seeds they hold. The spec invites that: "Two given seeds with one used letter are not refused … `export` scans each candidate seating".
- One seed has the owner's letter but is not the owner's, or it is the owner's seed with a forgotten passphrase. The latter is the very case §5c's "the seed's seating beside the plate's" rule exists for.
- `export` prints a run whose only member descriptors belong to the wrong key. `scantxoutset` finds nothing, and the heir reads "not proof of absence" while holding everything needed.
- The rule line and the count (4) say the plates were considered. Nothing tells the heir that they were dropped.

**Fix.**
- Do not group a seat that the rule filled from a plate or record with other seats. Alternatively, have the class path offer "keep the rule's fill" per seat whenever `self.seats[s]` is `Some`.
- Make the enumeration's product equal `count_with`. Enforce this with a `debug_assert_eq!(all.len() as u128, self.count_with(plates))`, or better, return an error on mismatch rather than ever emitting fewer seatings than counted.
- Add a RED row, for example `m12_export_vec_two_seat_letter_plate_vs_seed`, with fingerprints absent and present. It should assert that the plates-only run's descriptors are a subset of the run's.
- No current row asserts that the emitted seatings equal the count. That is why nothing caught this.

## Important

### I-1: under `--history` the heir file holds no main/probe calls and no discovery accounts, yet its window rule tells the heir to copy them

**Where:**
- `crates/mr-cli/src/export.rs:446-456`: the heir file writes `history_calls` *instead of* `quick_calls`;
- `:435-439`: the discovery accounts are dropped;
- `crates/mr-codec/src/export.rs:191-197`: `window_rule(true)` still begins "if a probe call returns any unspent output, copy window 0's main and probe calls …".

**Spec (§7 `--heir-file`):** "It holds window 0's main and probe calls (and, with `--history`, both history outputs)". Discovery accounts are left out of `--history`, but "the quick scan still covers them".

**Probe.** `export --seeds A,B --history --heir-file f` on OH with a `held:84:0` entry. The file has:
- no `scantxoutset` line;
- no `discovery:` label;
- the address-index output and one `importdescriptors`;
- the probe-call window rule.

The quick-mode file from the same inputs holds 256 discovery accounts.

**Failure scenario.** An owner writes the fallback with `--history`, which the advice line recommends for slot 0, marked rows and bundle accounts. Years later the heir has no `mr` and only this file:
- no BIP-85 child account is scanned at all;
- the instructions refer to calls that are not in it.

`m12_export_heir_file` asserts `window_rule(true)` in that file, which locks the inconsistency in.

**Fix.**
- With `--history` and `--heir-file`, write window 0's quick calls (including the discovery accounts) *and* both history outputs, as the spec says.
- Only then state the probe-call rule.
- Pin it: the history heir file contains `[0, 999]` and `[900, 999]` scan objects and the discovery labels.

### I-2: `--history`'s printed continuation `--next k+1` drops the run's target, so a discovery hit's gap walk (E46's reason) cannot be continued as printed

**Where:** `crates/mr-codec/src/export.rs:662-668` (`gap_rule_line(k)` has no target) and `crates/mr-cli/src/export.rs:1409-1421`. Contrast `next_line(k + 1, target)` at `:1375`, which keeps it.

**Probe.** `export --seeds … --history --next 0:A/12/3:84:0` (a discovery hit's own printed command) prints ``(`mr export <the same arguments> --history --next 1`)``. Neither reading of that command works:
- Run literally, with no target, `--history` drops every discovery account (`:435-439`). Window 1 of that child account is never produced.
- Kept alongside the original `--next 0:…`, it is refused: "--next may be repeated only with one k".

A member target (`--history --next 0:0/0`) has the same defect.

**Failure scenario.**
1. A discovery hit on a child wallet whose first 20 addresses all have history. That is typical: the hot wallet's "low indexes are spent".
2. The heir follows the printed gap rule. They get window 1 of every member and bundle account, and nothing of the child account where the funds are.
3. The Core rescan remains, but the gap-20 path the spec prints for Electrum/Esplora users is broken exactly where E46 says it is needed.

**Fix.**
- `gap_rule_line(k, target)`, printing `--history --next {k+1}{:target}`.
- A row asserting that the targeted continuation keeps the target and that `--next 1:<discovery entry>` with `--history` emits that account's indexes 20 … 39.

### I-3: `--heir-file` with a `--next` target writes a narrowed file under a header that claims the whole range

**Where:** `crates/mr-cli/src/export.rs:379-383` (member target) and `:421-430` (entry target) narrow `descs` before the heir file is written from them (`:446-456`). The header (`head`) is the full card's set id, horizon and "epochs 0 … e_hi".

**Probe.** `--heir-file f --next 3:0/0` on OH. The file's header says "epochs 0 … 7 (the default scan …)", but it holds **only member (0, 0)**, 2 descriptors.

**Failure scenario.** The file is "a pre-exported fallback that needs no `mr` tool … headed by the … epoch range it covers". An owner who narrows a run and adds `--heir-file` leaves the heir a file that silently covers one member while stating that it covers eight epochs. The heir cannot know. `m12_export_heir_file` covers only an untargeted `--next 2`.

**Fix.** Refuse `--heir-file` together with a `--next` target: a usage error, "the heir file covers the whole run". Alternatively, build the file's descriptor list before narrowing. Add a row for it.

### I-4: `--next` cannot be repeated, contrary to §7, and E46 does not record the deviation

**Where:** `crates/mr-cli/src/export.rs:642-653` (`one_next`): "--next: give one target per run".

**Spec (§7):** "`--next` may be repeated with one k." A user who reads several members' origins in Core's `desc` is meant to name them all in one run.

**Probe.** `--next 1:0/0 --next 1:1/0` exits 2, "give one target per run".

**Why Important.** It is not a funds miss, since each target can be run separately. It is, however, a normative deviation with a spec-contradicting refusal text, and E46 lists no such reading. The review brief asks whether E46 is hiding implementation errors, and this is one. I-2 compounds it, because it makes the refusal the only answer for a targeted `--history` continuation.

**Fix.** Either accept repeated targets with one k, emitting the union of the targets' descriptors, or add the refusal to E46 as an erratum with a suggested fold, and change the help and manual text.

## Minor

- **m-1: `--next` with a huge k panics; with a large k it emits ranges nothing can derive.**
  - Where: `crates/mr-cli/src/export.rs:1375` (`k + 1`) and `crates/mr-codec/src/export.rs:41-50`, whose ranges saturate.
  - Probe: `--next 18446744073709551615` exits 101 with "attempt to add with overflow", a panic trace on stderr.
  - The same problem at a smaller k: any k with k·1000 + 999 > 2³¹ − 1 prints scan objects over non-hardened indexes that do not exist, and Core refuses them.
  - Fix: refuse k > 2,147,482 (the last window below 2³¹) in `parse_next`, as a usage error.
- **m-2: a member target outside the card is accepted with exit 0 and 0 descriptors.**
  - `--next 1:0/99` on a 1-slot card prints "skipped: slot 99 at epochs 0 (invalid members)", "0 descriptors … about 0 s" and exits 0 (`export.rs:379-383`, `:493-503`).
  - A mistyped target silently scans nothing.
  - Fix: refuse s ≥ S and e past the set's last valid epoch, naming the card's bounds.
- **m-3: the discovery skip ignores the entry's account.**
  - `discovery()` skips child (L, len, i) at all four purposes when a child entry names it (`export.rs:1241-1263`), even when that entry is `A/24/0:86:5`.
  - Probe: the entry at account 5 leaves account 0 of child A/24/0 unscanned by anything (380 accounts, none for it).
  - This is spec-literal ("less the child a child entry already names"), and E46 reads it so. It is still a place where an heir can miss a child wallet's account 0.
  - Fix: skip only the (child, purpose, account) triples the bundle entry actually derives, or route the question to the spec thread under E46.
- **m-4: no M12 row drives a time-axis card through `export`.** `deadline_span` and `member_unlocks`' `LockKind::Time` arms (`export.rs:656-676`, `mr-codec/src/export.rs:490`) and the default range for a `delta_time` card are untested in M12. `e_hi` is M9's. Add one vector with an `after(<unix time>)` template.
- **m-5: the K! bound is checked for cards an entry target never emits.**
  - `seatings()` runs, and refuses over K!, even when `entry_only` sets `members = 0` (`export.rs:384-392`, `:779-790`). This finding is from reading the code; it was not probed.
  - Scenario: `--next 1:held:84:0` on a card whose plate seatings exceed K! is refused, although no member would be emitted.
  - Fix: skip the bound when `members == 0`.
- **m-6: the heir file does not say why a card has no members.**
  - "seats … are undecided: … nothing is emitted for this card" and the seating labels go to stdout only (`export.rs:772-777`, `:801-811`), never into `head` or the file.
  - An heir reading the file sees a card header followed by no member descriptors and no reason.
  - Fix: copy the per-card seat outcome lines into the heir file.
- **m-7: S5's six rows had no RED.** This is honestly disclosed in the build log, but it departs from plan §6's "RED rows first". The rows do pin real behaviour and would fail on regression. C-1 shows the gap it left: no row compares the enumeration with the count.

## Nit

- **n-1:** `m12_export_vec_r21i3_child_seating` (`tests/m12_export_keyed.rs:189-194`) asserts `.all(…)` over `lines_with(…, "  entry A/24/0:86:0")`, which passes vacuously when no account line is printed. Add `!is_empty()`.
- **n-2:** `m12_export_heir.rs:18-22` writes to `std::env::temp_dir()`, which is `/tmp`, and never cleans up. CLAUDE.md says to keep build output off `/tmp`. Use `CARGO_TARGET_TMPDIR`, as `m11_common::scratch` does.
- **n-3:** the commit messages miscount the RED rows:

  | Commit | Message says | Test file holds |
  |---|---|---|
  | `f625ec0` (S1 RED) | 41 rows | 42 |
  | `fe959ab` (S3a RED) | 19 rows | 20 |

  The build-log table is right.
- **n-4:** `m12_export_flag_seed_language` asserts only a non-zero exit for a position no seed has. Pin the code and the text.
- **n-5:** `check_children` (`export.rs:541-566`) keeps the *last* card's child letter when two given cards name the same child with different child letters. Its refusal says "on this card" without naming which card.
- **n-6:** in `--history` runs, the "child discovery: N accounts …" count line is still printed although those accounts are dropped from the run (`export.rs:415-439`).

## Checks that passed (evidence)

**Windows, ranges and objects**
- The windows are frozen and explicit: every scan object carries `"range": [lo, hi]`.
- Main calls cover k·1000 … k·1000 + 999, and probe calls k·1000 + 900 … k·1000 + 999, carrying the same descriptors.
- The `--next` line is printed beside every probe call, with the target kept in quick mode.
- `--history`'s address-index window is k·20 … k·20 + 19.
- The Core import objects are exactly `{"desc", "range": [0, 999], "active": false, "timestamp": 0}` with no label, in window 0 only.

**Batches**
- At most 1,000 descriptors (1,000,000 scripts) per main call and 10,000 per probe call. The Core import holds at most 1,000 descriptors.
- `m12_export_batches_1m` checks 1,000 + 202 against 1,202 descriptors.
- The exhaustive counts (18,990 epochs; 1,215,360 descriptors; 1,216 imports) match §7.

**Core-version lines**
- The v24 / v26 line appears before the first quick call.
- It also appears beside the Core rescan and in the heir file.

**Descriptors**
- Every `"desc"` in the probe outputs was checked with an independent BIP-380 checksum implementation: **1,064 of 1,064 valid**.
- No `'` remains in any of them.
- The origins are `[fp/499h/1h/(32r+i)h]` for members and `[fp/{44,49,84,86}h/1h/{acct}h]` for accounts, testnet coin type 1.

**Address equivalence**
- For OH (`wsh`) and LIANA (`tr`), epoch 3, slot 0:
  - the exported descriptors' addresses at receive index 5 equal `mr address --index 5`;
  - at change index 7 they equal `mr address --change --index 7`.
- The derivation used `--history`'s derivation of the *printed* h-form strings.
- `m12_export_history_gap20` and `m12_export_liana_c_ge2` pin the same equivalence.

**Range forms**
- The tip group is required with an axis and optional without one.
- An epoch-less card is refused any range but `--epochs 0..0`.
- `--epochs a..b` is clamped to the last valid epoch, and a > last is refused.
- `--exhaustive` scans 0 … last.
- `--horizon` precedence: the flag, then the card's field, then 10.
- Invalid members are skipped and named (epoch-21 vector).
- Change is included: each member emits both split chains.
- Every slot is scanned, and open slots are labelled "not for receiving".

**Children and discovery**
- Child discovery gives 128 accounts per seed, less the named child. The probe showed 3 seeds × 128 − 4 = 380.
- Discovery is excluded from untargeted `--history`.
- The E46 `--next 0:<discovery entry>` command emits that account's history window 0 and the Core rescan.

**Seatings**
- The K! bound is checked before enumeration.
- The `count_sorted` DP equals g!/(g−k)! over ∏ bin sizes!, and k!/(k−g)! over the same for g < k.

**(a0) and keyed seats**
- A mismatching plate or seed at a keyed seat is set aside with the warning, never refused.
- A keyed letter never collides and adds no factor (`m12_export_keyed_letter_no_collision`, `…_seating_count_keyed_seat_excluded`).
- The moved `apply_bindings` keeps M11 I-1: a keyed seat is only confirmed or its key set aside. `m11_fold`'s row passes.
- `member --for-spend`'s M11 suite passes unchanged.
- The old CLI `keys[pos - 1]` index panic is now a `BindingRefused`.

**Security**
- No ms1 string, `xprv`/`tprv` or seed words appear in any probe stdout, the heir files or the snapshots.
- The one exception is the spec-sanctioned "seed n read as English: <words>" line on stderr, which is M11's §5c print, not in the heir file.
- The clap scrub removes a pasted 12-word phrase given as the value of each of these:
  - `--child`, `--next`, `--epochs`, `--try-seatings`, `--horizon` and `--card`;
  - the positional card.
- The value parsers' own echoes (`parse_child`, `parse_next`, `parse_epochs`) go through clap and are scrubbed.
- The heir file carries xpubs only.
- New `Debug` derives (`ChildArg`, `Declared`, `EntryRef`, `Target`, `Next`, `Account`, `Enumerated`) hold no secret. `Source`, which holds a `Seed`, derives nothing.
- The snapshot guard's `t.starts_with("ms1") && t.len() > 3` still flags any real ms1 token, since ms1 strings are alphanumeric and far longer than 3 characters. The exact-fixture ms1 match (`m11_golden.rs:345`) is independent of it. The guard now reads the `m12_golden` snapshots and knows seed H.

**Portability**
- CRLF is normalised in `calls`, `lines_with`, `run_text` and the heir-file `read`.
- `2d65298` pins `bin_name = "mr"`, so the `Usage:` line is platform-independent.
- The goldens record no path or temp directory and are deterministic.

## E46 judged

- **The erratum is right.** k ≥ 1 cannot express the discovery hit's `--history` command, which needs window 0 and the rescan. Admitting `--next 0:<target>` is the minimal fix, and the suggested fold is sound.
- **The readings are defensible**, and none contradicts the spec's text:
  - the h-form descriptors;
  - `--card` taking one value per card;
  - the input-position `--child` reading pending the passphrase prompt;
  - the seating count and K! texts;
  - that undecided plates emit nothing without `--try-seatings`;
  - the batch sizes and `bin_name`.
- **E46 is incomplete, though, and in two places it covers for the implementation:**
  - (a) the refusal of repeated `--next` (I-4) is a spec deviation that E46 does not list;
  - (b) the heir file under `--history` drops the main and probe calls and the discovery accounts (I-1), against "holds window 0's main and probe calls (and, with `--history`, both history outputs)". E46's heir-file reading mentions only the header, the dropped `mr` commands and the privacy line.
- **E46 is silent on I-2**, the targeted `--history` continuation, which is exactly the path its own erratum creates.
- **The seed-candidate reading hides C-1.** It says "seed candidates (§5c (b)/(c)/(d)) are enumerated without the flag", which reads as complete, but the plate-vs-seed candidates are not all emitted.

## Manual (mnemonic-toolkit `36d635f`)

- The `export` flag table matches `mr export --help` verbatim, flag by flag and in the same order. Only the `|` inside code is escaped as `\|` in the Markdown, and `-h, --help` is omitted as in the other verbs' tables.
- The synopsis `mr export [OPTIONS] <mr1>...` matches the `Usage` line.
- The worked example's "16 descriptors, 16,000 scripts, about 33 s" agrees with `scan_seconds(16,000, 1)`.
- The prose is accurate except where the code is wrong (C-1, I-1). Update it in lockstep with the fixes, including the `--next` repetition wording (I-4).
- `scantxoutset` was added to cspell.

## Bookkeeping

- **TRACE.** "All 109 M12 rows pass by exact name, 109 of 109" is honest (re-run above). The build-log table sums to 109, and the 1,153 workspace count is reproduced.
- **FOLLOWUPS: `mr-m12-forspend-bindings-library`, resolved `1a0b76d`.** Honest: `member --for-spend` and `export` both call `Seating::apply_bindings`.
- **FOLLOWUPS: `mr-m11-m13-seeds-kits-wiring`, M12 part resolved.** Honest as to flags, but its "`--try-seatings [K]` … `Seating::enumerate`" claim now carries C-1.
- **FOLLOWUPS: `mr-flag-coverage-trace-names`, M12 part resolved (76 pairs).** Honest: `LIVE` includes `export`, and the test asserts 76.
- **FOLLOWUPS: `mr-spec-errata-e46`.** `open` is honest, but the entry should gain I-1, I-2 and I-4, or those should be fixed.
- **Suggested FOLLOWUPS or fold items:**
  - C-1 (blocker, with a vector);
  - I-1 to I-4;
  - m-3 for the spec thread.
