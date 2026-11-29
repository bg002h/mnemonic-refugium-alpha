# Whole-diff review r1: JF items 7, 8, 17 and the items 13/14 r2 Nits

Reviewer: independent adversarial execution review (Claude Opus 5.5), 2026-10-01.

Scope:
- mnemonic-refugium `bcdf797` (RED), `84c5bfd` (GREEN) and `ec28a0b` (docs: E51, TRACE, FOLLOWUPS) on branch `claude/project-thread-o0042a`;
- toolkit `09ec351` (`docs/manual/src/40-cli-reference/45-mr.md`).

Inputs:
- `/mnt/project-files/journeys/FIXLIST.md` items 7, 8 and 17;
- `/mnt/project-files/journeys/reports/J5-upgrade-epoch.md` F1, F2 and F5;
- `design/agent-reports/whole-diff-mr-JF-items-2-6-13-14-r2.md` r2-N-1 and r2-N-2;
- `design/SPEC_refugium_mr1.md`, which is normative.

## Verdict

**GREEN: 0 Critical, 0 Important, 1 Minor, 5 Nits.**

## Gates run (detached worktree of `ec28a0b`, since removed)

- **Full suite:** `cargo test --locked --workspace --no-fail-fast` gave 1,760 passed, 0 failed and 30 ignored. This matches TRACE's total.
  - `cargo-nextest` is not installed in this container, so plain `cargo test` was used.
  - TRACE says the full GREEN run had the 3 changed rows red and only reran them by name. This run is the first full pass on the final tree, and it is green.
- **Reviewer probes:** two scratch test files, not committed. Results below.

## Item 7: `current` never offers a lead below `--min-lead`

**Spec.**
- L816 (r32 N-3): "`current` takes `--min-lead`, never offers a lead below it, and reports a slot that ends within the heir's scan".
- L10282-10283: "the longest lead the slot allows, never below `--min-lead` (default 30 days, r32 N-3)".
- L10240-10246 sets the units: "`current`'s `--min-lead` takes the same form and the same conversion (not §6's 600 s for `create`, `upgrade`, `member` and `address`)".
- The spec does not say what happens when `--lead` is below `--min-lead`. Both readings, searching at `--min-lead` or a usage error, fit "never offers". E51 item 7 takes the first and records the second as an owner choice. That is acceptable, and the build matches it.

**Code.** `crates/mr-codec/src/current.rs` (`answer`, about L257-265) searches at `max(lead, min_lead)`. The refusal text then names the lead actually used. `floored_lead` warns once per run from `crates/mr-cli/src/current.rs:161-170`, before the slot loop.

**Why `address` then accepts the answer.** Every measured lock of the answer satisfies the conditions below, and so passes `deadline_verdict` (`guard.rs:1499-1554`) at the same whole-day M:

| Lock kind | What `current` guarantees | What `address` needs |
|---|---|---|
| Height | `(v − h)·540 ≥ L ≥ M`, so `v − h ≥ ⌈M/540⌉ ≥ ⌈M/600⌉` | `lead.blocks = ⌈M/600⌉` |
| Time | `v − t ≥ L ≥ M` in seconds | the same comparison in seconds |

- The e_hi branch answers `top` only when `lead(top) ≥ min_lead`, so it is covered as well.
- `open`-set locks are excluded by `current` but checked by `address` without `--open-slot`. That gap predates this diff and has its own consent, so it is not counted here.

**Probe: height axis.** OH on testnet, Δ 52,560:
- tips from 1,230,000 to 1,320,000, every 2,111 blocks;
- leads `1`/`30`, `1h`/`30`, `29`/`30`, `1`/`1` and `2d`/`30`;
- for each, `current` then `address --epoch <answer> --min-lead M`.

**215 of 215 handed out.**

**Probe: time axis.** A time card, `after(1,900,000,000)`, Δ 15,778,800 s:
- tips from 40 days before the deadline to 200 days after it;
- 48 of 48 handed out;
- for every `--lead 1`, the answer equals the `--lead 30` answer.

Across both probes, `current` never answered an epoch that `address` refused.

## Item 8: a tip no chain can have

**Constants, checked against authoritative source.**
- `LOCKTIME_THRESHOLD = 500_000_000` matches Core `src/script/script.h`.
- Genesis `nTime` values were checked against Core `chainparams.cpp` and against the vendored rust-bitcoin `vendor/bitcoin/src/blockdata/constants.rs:129-173`, which mirrors Core:

| Network | Genesis `nTime` | Matches |
|---|---|---|
| main | 1231006505 | yes |
| testnet3 | 1296688602 | yes |
| testnet4 | 1714777860 | not used (see below) |
| signet | 1598918400 | yes |
| regtest | 1296688602 | yes |

**testnet4 is not a supported network.**
- `Network` has only Main, Signet, Testnet and Regtest (`crates/mr-codec/src/network.rs:10-20`).
- `testnet` maps to `bitcoin::Network::Testnet`, which is testnet3.
- The anchor table names the testnet3 genesis (errata L996).
- If someone runs testnet4 under `--network testnet`, the testnet3 genesis is an earlier, looser bound. It never refuses an honest testnet4 tip; it only fails to catch a time between 2011 and 2024. **No finding.**

**Every verb that takes a tip.**

| Verb | How it reaches `check_tip` | Mode | Test or probe |
|---|---|---|---|
| `current` | `TipArgs::check` | Refuse | jf8 row |
| `address` | `TipArgs::check` | Refuse | jf8 row |
| `member` without `--for-spend` | `TipArgs::check` | Refuse | probe: exit 1 |
| `create` | `create.rs:1361` | Refuse | probe: exit 1, `--accept-tip` too |
| `upgrade` | `run_upgrade` → `run_mapped`, same line | Refuse | shared path, not run |
| `export` | `export.rs:322` | WarnOnly | probe: warns and exits 0 |
| `member --for-spend` | no check | none | probe: exit 0 (spec L8590-8591) |

**Edge values (probed).**
- Heights: 499,999,999 passes this check (the anchor warning then fires on signet); 500,000,000 and 4,294,967,295 are refused.
- Regtest time: genesis − 1 is refused; the genesis time itself is answered.
- `--accept-tip` never overrides this check (`check_tip` returns `Err` before `apply`).
- The height check runs first, so the swapped pair names the height. That matches E51.

**Existing rows changed.**
- `m13a_create_flag_accept_tip` and `m13b_upgrade_flag_accept_tip` moved their signet time from 1.0e9 to 1.7e9. This does not weaken them: height 1,000,000 on signet extrapolates to ≈ 2.199e9, so 1.7e9 is still about 5,775 days off and still asserts "disagree by".
- `m9_guard`'s `every_error` lists the two new variants.

**`#[ignore]`d Core rows (`m14_regtest.rs`).**
- Every tip comes from Core (`core.height()` and `core.mtp()`, or after `set_time(2,145,916,800)`). All are after regtest's genesis and below 500,000,000.
- Every `current` call has a lead at or above its `--min-lead`: `MIN_LEAD = "1d"` (`m14_common/mod.rs:710`), and `Migration::current` passes the card's own M.
- No row matches a lock-up-window line.
- None is affected, as TRACE says.

**Output allowlist.** The new texts quote only parsed numbers and flag names. `floored_lead` echoes `--lead` and `--min-lead`, which are parsed durations, already printed by the earlier refusal text.

## Item 17: the lock-up window in ranges

**Code.**
- `guard.rs:1281-1319` groups by (earliest keys, other keys, axis).
- `row_epochs` is ascending, and `epochs_text` sorts, dedups and splits runs that are not consecutive ("0, 5-100"), so no epoch is dropped.
- Windows are folded with min and max.
- A pair short at a single epoch with one window prints exactly the old line, `slot s, epoch e: … opens N blocks …`.

**Probe.** LONG_SLEEP with row `add-wait:9000 keep keep`:
- At Δ 52,560 and tip 1,250,000 (create and upgrade), 9,490 old lines collapse to two:
  - `slot 1, epochs 0-9488: the @0 path opens 1,000 blocks before the @1 path …`;
  - `slot 1, epoch 0: … before the @2 path …`.
- At Δ 5,000, 99,749 old lines collapse to two.
- In every case the safe-gap line is last.

**Spec.** §6 L7994-8011 refuses per row and prescribes no line per epoch, so the reading in E51 is sound.

## Nits from the r2 review

**r2-N-1.** The records line now reads "`member` and `address` take a record only to confirm a seed". This matches §2 L3339-3341. Only that line changed in the ten snapshots.

**r2-N-2.** The `Sets` branch now computes `min |x|` over the sets within the group and flags when it is ≥ 2. This is exactly the fix r2 proposed, and the doc comment at `create.rs:817-826` states the rule.
- The non-vacuity probe passes. With the same template and only {@4, @5} on one seed, the group **is** flagged ("alone meets the quorum").
- So the group setup is real, and `jf13_create_same_seed_quorum_fewest_signatures`'s `lacks` check is meaningful.

## Findings

### r1-M-1 (Minor): `export` with an impossible tip still prints negative-year dates and sizes its scan from the impossible height

**Where:** `crates/mr-cli/src/export.rs:320-330`. The warn path continues with the tip as given, and dates are then extrapolated by `tip::height_date` (`crates/mr-codec/src/tip.rs:232`).

**Failure scenario (probed).** `export --height 1759300000 --time 916000 --keys <plates>` on OH (testnet):
1. It warns "tip height 1,759,300,000 is not a block height …".
2. It then prints `deadlines from height 1,260,000 (≈ -28114-08-04) to height 499,949,280 (≈ -19580-02-14)` and `@1 from height 1,260,000 (≈ -28114-08-04)`.
3. It scans every epoch 0 … 9488: 18,978 descriptors, about 61 minutes.
4. It exits 0.

`--height 4294967295 --time 0` prints `≈ -71504-06-05`. This is J5 F5's symptom, a negative-year date, which FIXLIST item 8 names (`format_date`, tip.rs `:169`). It is still reachable in the one verb that keeps going.

**Why only Minor.** The spec keeps `export` warn-only (L8588-8591, "as a warning only"). The warning is printed first, and recovery is not blocked.

**Fix.** When `check_tip` finds the tip impossible in `WarnOnly` mode, have `export` date heights from the network's anchor or genesis, not from the impossible tip. Otherwise, print heights without a date. The scan range can stay as it is, because erring wide is safe. Alternatively, take E51's listed owner choice and refuse in `export` too.

### r1-N-1 (Nit): the `older()` warning compares with the unfloored `--lead`

**Where:** `crates/mr-codec/src/current.rs:381`, `:391` (`older_lines` uses `q.lead` and `q.lead_text`).

**Scenario.** `current --lead 1 --min-lead 30` warns "the lead used is 30". It then omits the "before your lead of …" warning for a relative path that opens after 12 days, which `--lead 30` would warn about.

E51 item 7 states this choice and quotes L10259-10261 ("below L"), so it is documented. Still, one run uses two different leads.

**Fix.** Either compare with the floored lead, or keep the current behaviour and say in the warning that the relative-path check uses the given `--lead`.

### r1-N-2 (Nit): window groups are keyed by key sets, not paths

**Where:** `crates/mr-codec/src/guard.rs:1287`.

`ShortWindow` carries no `leaves`. `FarPath` (L1340-1345) notes that "two paths may share keys", and two such paths would merge into one line with a combined window range. If both are short at the same epoch, `es` holds that epoch twice, and the line reads "slot s, epochs 3: …" (plural, single epoch). That contradicts E51's "a pair short at one epoch keeps the old line exactly".

This is unlikely in practice, and the text the user sees is otherwise right.

**Fix.** Choose "epoch" or "epochs" from the deduped count, or add the leaves to the key.

### r1-N-3 (Nit): test gaps

- **`jf17_lockup_window_runs_collapsed`** (`crates/mr-codec/tests/jf_items.rs:510`) checks only `starts_with("slot 1, epochs 0-")` and `≤ 4` lines. It never exercises:
  - the "A to B" window range;
  - a split of runs that are not consecutive;
  - the upgrade epoch-0 prefix ("0, 5-…").
- **`jf8_export_swapped_tip_warned`** (`crates/mr-cli/tests/jf_items.rs:1333`) does not assert that `export` goes on (exit code), so a regression that refuses there would pass.
- **No CLI row** covers the impossible-tip refusal in `create`, `upgrade` or `member`. They share `check_tip`; the probes confirmed `create` and `member`.

### r1-N-4 (Nit): TRACE miscounts the row kinds

**Where:** `design/TRACE_mr_v0_1.md:2909`. It says "P 5, W 4, O 2". The 11 rows in its own table are P 4, W 4 and O 3:
- **P:** `jf8_check_tip_height_threshold`, `jf8_check_tip_time_before_genesis`, `jf8_current_swapped_tip_refused`, `jf8_address_time_before_genesis_refused`;
- **W:** `jf7_current_min_lead_floors_lead`, `jf8_check_tip_impossible_warn_only`, `jf8_export_swapped_tip_warned`, `jf13_create_same_seed_quorum_fewest_signatures`;
- **O:** `jf7_current_answer_address_hands_out`, `jf17_lockup_window_runs_collapsed`, `jf14_create_records_line_member_address_confirm`.

**Fix:** correct the count.

### r1-N-5 (Nit): "an epoch `address` hands out at the same `--min-lead`" overclaims slightly

**Where:**
- toolkit `docs/manual/src/40-cli-reference/45-mr.md:336-340`;
- `design/SPEC_ERRATA_mr_v0_1.md:4706-4707`.

**Two problems.**
- `address --min-lead` takes whole days only (`crates/mr-cli/src/handout.rs:103`, `parse_days`). `current --min-lead 12h` or `2y` has no "same" `address` value.
- `address` also runs the open, lock-up and horizon guards. What is guaranteed is only that the deadline check passes.

**Fix.** Say "an epoch whose deadlines `address` accepts at the same `--min-lead`, in whole days".

## Counts

0 Critical, 0 Important, 1 Minor (r1-M-1), 5 Nits (r1-N-1 … r1-N-5). **GREEN.**
