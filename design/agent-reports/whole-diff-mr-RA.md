# Whole-diff review — phase RA (re-anchor to spec `5a12acd`)

- **Branch / diff:** `ra-impl`, `git diff 1b1e03b..HEAD` (HEAD `21afe56`), 15 commits: stages A-D (RED, GREEN, vectors each; C also has `de0002e` and `060cdc9`) and the docs commit.
- **Normative sources:** `design/SPEC_refugium_mr1.md` at `5a12acd` (the worktree copy is byte-identical to `git show 5a12acd:…`); plan §3 RA and the §14 fold maps; TRACE; errata E30-E36; FOLLOWUPS.
- **Reviewer:** independent adversarial whole-diff review (plan §6), 2026-09-29. I edited no file except this report. Probes ran in a scratch copy under `/home/claude/scratch-ra-review/`, never `/tmp`, and I deleted the copy afterwards.

## Verdict

**GREEN: 0 Critical, 0 Important, 6 Minor, 5 Nit.**

Every behaviour change I checked matches `5a12acd`, or matches the recorded default of an open erratum (E30, E31, E33, E34, E35). I found no weakened test. Each departure the implementer reported is justified. Both parts of E36 are real spec defects, but part 2 argues from a premise that is only half right (m-3). No secret appears in Debug output, error text or vectors.

## Gates (each run once, output captured to a file; `target/` in the worktree, not `/tmp`)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --no-fail-fast` | 694 passed, 0 failed, 2 ignored; EXIT 0 |
| `cargo test --locked --workspace --doc` | 1 passed; EXIT 0 |
| `cargo fmt --check` | clean; EXIT 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | clean; EXIT 0 |
| `bash ci/repro/vendor-freshness.sh` | OK: md-codec 433 files and miniscript 98 files grounded; EXIT 0 |
| 114 RA names by exact name | **114 of 114**: each name appears exactly once as `test <name> ... ok` in the captured full run |
| Corpus drift gates M3-M10a | all pass (`m3_…`, `m4_hdr_corpus_family`, `m5_row_corpus_committed`, `m6_pay_corpus_committed`, `m7_id_corpus_committed`, `m8_chunk_corpus_committed`, `m9_corpus_committed`, `m10a_corpus_committed`, `corpus_drift_gate`) |

How the 114 were counted: the plan's stage lists (105 names), plus the eight `m9_*_readings_*` rows and `m3_lexer_repeated_placeholder_refused` from TRACE, give 114 distinct names. I matched them by exact name against the single captured run, so the suite ran only once.

`cargo-nextest` is **not installed** on this box (`cargo nextest` gives "no such command"), so the repo CLAUDE.md fallback `cargo test --locked --workspace` stood in, as it did for the implementer.

## Correctness against `5a12acd`, by behaviour

1. **Bundle entry order** (§3 L2052-2063; E30). The writer sorts in `Header::canonical` (`header.rs:420-424`) by `entry_bits`, the entry's own encoded bits, MSB-first, compared as `Vec<bool>`. Entries are self-delimiting, so lexicographic order is the spec's order. `check_round_trip` compares against `canonical()` (`card.rs:1159`), so a caller that passes an unsorted list still round-trips. The reader (`check_bundle_order`, `header.rs:994`) runs after every per-entry rule and before the rounds field, and is strict (`<=` refuses). The own-set-id and two-seats rules stay at step (3), which is E30's default, and master's E30 fold adopts it. `m4_hdr_bundle_entries_written_sorted` checks all six orders of the spec's vector against an independent raw writer. Correct.
2. **md1 version 4 or 8** (§3 L2280). `card::md1_version` reads bits 1-4 of the carried run, the version after md1's divergent bit. This matches md-codec's `Header` (`vendor/md-codec/src/header.rs:42`). The function refuses every other value before any md-codec call (`card.rs:478`), and that is step (2) of §4's decode order. Correct.
3. **Chunk count** (§9 Q11 L7895). `check_set` refuses unless count = `chunk_count_min(total)` and the slices are the writer's at that count (`chunked.rs:371-375`). `frame` can still frame at any count, but `encode_card_chunked` then fails its own decode round trip with `ChunkSizes`. `m8_chunk_prop_round_trip` now checks the refusal on both sides for 50 or more cases. Correct.
4. **U** (§3 L1834). `U_ENCODING` is a normative constant outside `PROVISIONAL` (`layout.rs:115`); the vectors cover 16, 0 and 17. Correct.
5. **2016·ρ threshold and ties** (§6 L5290, region rule L5334-5345). `threshold_piece(Time)` = {b: 2016}. `open_regions` builds the member's "within" as ∀i `le` (closed), slot 0's "not within" as `lt` (strict), and "earlier" as ∀i `m_i + thr < s_k` (strict) (`guard.rs:2412-2425`). `early_lines` uses the same closed "within". `window_end` bounds with 2016·660 s, the largest threshold. `reorder_regions` is only a refactor. I re-derived the exact deposit bounds in the new `m9_guard_ownwallet_exact_decision` time-axis case (1,798,371,360 and 1,797,469,440 … 1,798,911,360) by hand; they agree. Correct.
6. **Seat check `sc:`** (§7 L6800-6838). SHA-256("mr1/sc" ‖ chain code ‖ key), first 10 bytes, five groups (`render.rs:500`). I recomputed the TV1 values independently in Python: `d3f57d6c628c99c41d6c` is produced, and the key-first value (`547d2aa28e47a7ba3276`) and the untagged value (`61d908f6202a0ef3da28`) are not. Correct.
7. **Per-device registrability and foreign keys** (§7 L6751-6787, E34). A card-only seat is carried as depth 0, child 0 and parent fingerprint 0, with `--network`'s version and the card's `[fp/path]` when the card has fingerprints (`render.rs:830-840`). This is exactly md-codec's `xpub_from_tlv_bytes` (`vendor/md-codec/src/derive.rs:58-60`) re-serialised. The signet vector's card-only key is `tpubD6NzVbkrYhZ4…`, which is depth 0. `for_registration` checks for a disputed seat first, then refuses only when no carried seat counts, naming card-only, no-origin and dropped-given seats. `SeatFill::supplied` is set on every seed, child, record and plate fill (`seating.rs:830-903, 987, 1106, 1261`), so a seeded seat is never taken for card-only. Correct.
8. **Per-member invalidity** (§5a L3044). There is no code change; the evaluator already returns the invalid member, and the vector confirms it. Correct.
9. **`opens_soon` 660/540 s** (§5c L3713-3733, L4528; E31, E33). The decision uses 660 s for the path, and the threshold is 2016 blocks or 2016·660 s. The tie is taken from the caller: Closed for the heir test, `spend_slots` and the hot-path warning, and Strict for hot/cold, the E31 default at `5a12acd`. The print is at 540 s, rounded down. `days_text` prints "N days", then "N hours", then "less than 1 hour", with the singular forms (`hot.rs:551-567, 575-596`). `older(144)` gives 77,760 s, printed "after 21 hours". Correct.
10. **`--heir-holds-hot-path`, every-seat first** (§5c L3757-3776). For each role, the order is: the every-seat check, then the test without `hot` (no override), then the rerun with `hot` held, in `create` only (`kits.rs:1127-1184`). The flag does not override the test without `hot` (`m10a_kit_heir_spends_today_refused` asserts this). The refusal text is the spec's verbatim. Correct per role; see m-1 for runs with two or more heirs.
11. **Kit notes** (§5c L3777-3810; §7 L6270-6292, L6471-6482). The three hot-child forms are all built. "No `--hot`" takes precedence. The empty-list form uses "from <date>" when an absolute lock is at least as late as tip + relative lock, at 9 minutes a block, and otherwise prints "after N". Both parentheticals are built. The heir's cheap-wallet suggestion is dropped where the rerun fires or where `hot` would hold every seat. The privacy, origin-path, "read by `mr`" and parent-plate lines are in every kit. I printed the full r21 I3 kit notes in a probe and they read as specified.

## Departures reported by the implementer

- **Six kit vectors changed by the every-kit notes.** Justified. In each diff, every added line is one of the privacy, origin-path, "read by `mr`" or parent-plate lines. The two removed-and-replaced lines (in `m10a_hot_vec_no_cold_owner_key` and `m10a_hot_vec_parent_own_letter`) drop the "or list the hot child" clause for an owner-heir `bob=heir:H`, whose role with `hot` would hold both seats. §7 L6290 requires that drop. No vector changed that should not have.
- **Rows changed under their names, `m9_guard_exact_integer` included.** Justified. The closed "within" moves the `set-wait:2016` tie from "not open" to "open, short only". The test now pins both sides (2016 open, 2017 not open), so it is stronger than before. The same holds for `m9_guard_rates_open` and `m9_guard_open_definition`: the new cases add 983, 984 and 2017, and assert `earlier` exactly. No assertion was dropped without a stronger one replacing it. The removed M8 "every chunking has one digest" check is now contrary to the spec and has a refusal check in its place. The M7 self-reference index is now always 0 because the writer sorts.
- **Seeded and plated seats are not told apart** (E35 last bullet). Justified: no output at `5a12acd` depends on the difference (Nit n-3).
- **New optional fields on `KitCase`/`SeatCase`.** Justified: all of them are `#[serde(default, skip_serializing_if)]`, so the committed vectors do not move.
- **E35.** Each bullet is a reasonable reading and is pinned by a row. Master's r43 M-2 later supersedes the bare-height reading; see §6 below.
- **E36 part 1 (the `andor` Z).** Correct. `pk(@1)` is B-typed, so §5a L3069 gives `andor(pk(@0),pk(@1),0)`, which is Bdu and valid as `or_d`'s X. The spec's "type error" at L3191/L3286 is wrong, and master still carries it.
- **E36 part 2 ("already past").** The defect is real, but the stated reason is only half right (m-3).
- **TRACE conflict on `m4_hdr_vec_bundle_refusals_keep_reason`.** The row's Rule text is what is wrong. The build follows E30, and master's E30 fold says the same: "a card failing one of them and the order refuses at the order" (m-4).

## Findings

### Critical

None.

### Important

None.

### Minor

**m-1. With two or more heirs, the refusal a run reports depends on role order: a flag-able refusal can hide a refusal the flag cannot override.** `crates/mr-codec/src/kits.rs:1127-1184`. `heir_tests` runs all three checks for one role before it moves to the next. A probe (4-seat `tr` template, `--hot @1`, roles `alice=creator:A,B`, `bob=heir:H,hot`, `carol=heir:B`, where `pk(@3)`, carol's B, spends now) shows the effect:
  - With bob first, the run refuses `HeirHotPath{bob}`, which tells the user to rerun with `--heir-holds-hot-path`.
  - With the flag, the same run then refuses `HeirSpendsToday{carol}`, which has no override.
  - With carol first, the run refuses `HeirSpendsToday{carol}` straight away.

  §5c L3758-3760 ("the every-seat rule … is checked first") and L3845-3848 (a run refused by the every-seat rule or by the test without `hot` names that rule and not the flag) mean the flag should be suggested only when it would help. **Fix:** split the loop in two. The first pass runs the every-seat check and the test without `hot` (and collects the notes) for every heir role. The second pass runs the rerun for every role. Add a row that asserts `HeirSpendsToday{carol}` for both role orders.

**m-2. `HotHistory::other_card_letters` is never read, so `m10a_hotchild_sibling_letters_not_taken` holds trivially.** `crates/mr-codec/src/hot.rs:214` and `tests/m10a_hot.rs:1146-1172`. `hot_child_search` has never looked at the history for "taken" letters. The row's RED failed only because the field did not exist, so the test cannot fail as long as the search ignores the history. The behaviour is correct (§5c: sibling letters never make a letter not free), but the new field is dead API. **Fix:** either consume the field where the spec's warning is due (a chosen child's letter used by a `--bundle-card`/`--sibling` card warns, and M13a prints it) and assert the warning, or drop the field and mark the row as a behaviour pin of `taken` alone.

**m-3. E36 part 2's premise is overstated.** `design/SPEC_ERRATA_mr_v0_1.md:1654-1670`. It says "A template `after()` is anchored (§5): at the first receivable epoch … it sits at or after the tip plus the minimum lead". That holds only when the header carries a **time** delta. §5 L2875-2880 shifts only kinds "whose delta the header carries", and §3 L1906-1909 allows a kind with no delta and no anchor. On a height-delta card, `after(1700000000)` stays fixed and really is past at tip time 1,787,000,000. What then blocks the spec's vector at `create` is §6's deadline guardrail (L5714-5721), which refuses a member with an already-past absolute lock unless given `--accept-deadline`. **Fix:** restate the problem: either the lock is anchored (time delta) and never past at the first receivable epoch, or it is unanchored and §6 refuses it without `--accept-deadline`. The suggested fold should name both routes (e.g. "with `--accept-deadline` on a height-delta card", or a time-based `older` alone). The library workaround (zero lead, Δ_time 87,000,000 s) stays valid.

**m-4. The TRACE Rule of `m4_hdr_vec_bundle_refusals_keep_reason` contradicts E30.** `design/TRACE_mr_v0_1.md:1588`. It says the self-reference and two-seats vectors "still refuse for [their] own reason when [their] entries are out of order". Under E30, which master's fold adopted, they refuse at the order. **Fix:** reword the Rule: "each per-entry refusal vector (repeat, two child entries, child letter = parent's, kind 3) keeps its reason when out of order; the self-reference and two-seats vectors are in order and keep theirs (E30: out of order they refuse at the order)."

**m-5. One of the "out of order" cases in `m4_hdr_vec_bundle_refusals_keep_reason` is in order.** `crates/mr-codec/tests/m4_header.rs:2127`. `vec![card_entry(9), child_entry(0, true, 1, 0, 3, 0)]` puts kind 0 before kind 2, which is ascending, so it does not exercise "own reason despite the order". **Fix:** swap it to `vec![child_entry(0, true, 1, 0, 3, 0), card_entry(9)]` and keep the `BundleChildLetterIsParent(0)` expectation. Index 0 is still the child entry, because the per-entry rule fires on entry 0 as soon as it is read.

**m-6. The gate recorded in the plan and TRACE is not the plan's §6 gate, and the substitution is recorded only as a side note.** `design/IMPLEMENTATION_PLAN_mr_v0_1.md:413` and `design/TRACE_mr_v0_1.md:1790`. The substitution is allowed: repo CLAUDE.md permits `cargo test --locked --workspace` where nextest is not installed, and I confirmed it is not installed. But plan §3 RA "Close" still names `cargo nextest run --locked`. **Fix:** in RA's Close bullet, say "`cargo nextest run --locked`, or `cargo test --locked --workspace` where nextest is absent", so the phase-close record matches the gate that ran. Alternatively, install `cargo-nextest` on the build box before M10b.

### Nit

- **n-1.** `crates/mr-codec/src/kits.rs:402`: `KitCard::new` defaults `network` to `Testnet`. A caller (M13a) that forgets to set it prints coin type `1'` in every origin-path note on a mainnet card. Make `network` a parameter of `KitCard::new`, or record the obligation on the field's doc comment and in FOLLOWUPS for M13a.
- **n-2.** `crates/mr-codec/src/kits.rs:1333-1336` (E35 first bullet): §5c L3792 says "the note **first** says …". That reads as one note that opens with the (0, 0) sentence, while the build emits two notes. The E35 reading is recorded and acceptable. If the spec thread folds E35 the other way, the change is one `format!`.
- **n-3.** E35 last bullet and `render::SeatSource`: the plan said "seeded, plated, card-only"; the build records `Seated`, `CardOnly` and `Dropped`. This is fine now. Note it in FOLLOWUPS if M11's registration note ever has to say "plate" as opposed to "seed".
- **n-4.** `crates/mr-codec/src/error.rs:1834-1845`: when the canonical count is over 64, `chunk_sizes` gives `None` and the text reads "written in 0 chunks as []". This is reachable only with chunks carrying more than 45 bytes. If such a set is possible, add a guard or a separate message.
- **n-5.** `crates/mr-codec/src/header.rs:420-424`: `canonical()` sorts on every `flags()` and `encode` call, re-encoding each entry each time. That is harmless at 16 entries at most. A comment that `flags()` calls it would stop a later reader from assuming `canonical()` is cheap.

## Secrets

- **Debug output:** the new types (`PolicySeat`, `SeatSource`, `Tie`, `HotHistory.other_card_letters`, the new `KitCard`/`KitSeat` fields, `Error::HeirHotPath`/`BundleOrder`/`NotRegistrable`) carry only public data: xpub text, seat checks, letters, indices and names.
- **Vectors:** I scanned the new and changed vectors for `xprv`/`tprv`, mnemonic, entropy and seed-word fields. The only hits are seed labels ("A/a") and note text that mentions passphrases. No secret material.
- **Errors:** the new error texts name seats and heirs only.

## Where master's spec (PR 5, `origin/master`, head `eef1a62`) already changes RA's defaults

I list these without judging RA against them; they are input for the next re-anchor. Sources: master's "Build impact" block and the r43-r46 fold notes (`specmaster` L1393-1680).

1. **"Under" is closed (r43 M-4).** The hot/cold test counts `older(2016)`, so `m10a_hotcold_vec_time_older2016_tie_passes` inverts to a refusal and `Tie::Strict` in `hot_cold_guard` (`hot.rs:641`) becomes `Closed`. The template `older()` warning fires at `older(2016)` (`m9_guard_template_short_older`, `guard.rs:1857-1859`). E31 at master says "within" and "under" are one test, at most the threshold (r44 N-5).
2. **Thousands separators in every printed message (r43 M-2, r44 M-6).** The `hot` note's "for a deposit at tip 1,250,000" replaces E35's bare-height reading (`kits.rs` `slot0_opening`'s `tip_text`). Printed Unix times take separators; indexes and labels never do.
3. **Counting reading for every key-set test (r43 I-2, r44 M-4, r45 I-2).** v(S) is evaluated bottom-up in place of signer-path enumeration. This covers the heir test and rerun (`spend_slots`, `rerun_fires`, `heir_no_hot_suggestion`), the hot-path warning, "key @i alone spends", hot/cold, the single-sig root, no-cold-owner-key and survivability. `thresh` counts the k-th smallest.
4. **Hot/cold "multi-key quorum" is one definition (r44 I-1, r45 I-1).** A key set S of two or more seats is a quorum only if v(S) < v(S \ {τ}) for every seat τ in S. The build's E29 k-subset reading refuses a dominated path, for example `wsh(or_d(pk(@2),and_v(v:pk(@0),or_i(and_v(v:pk(@1),older(5000)),older(100)))))`, where master passes.
5. **A `multi` fragment is never enumerated (r43 M-8).** The E29 `TooManyPaths` refusal goes.
6. **Repeated placeholder is a D rule (E32 as folded, r44 M-1, r45 M-3, r46 M-3).** Master extends RA's `create`-only refusal (`m3_lexer_repeated_placeholder_refused`) to `upgrade`, `decode` (§4 step (4)) and every verb, with the lexer's text as the only text, in `wsh()` and `tr()` alike.
7. **Hash fragments (r45 M-2, r46 M-2).** `create`/`upgrade` refuse them with new texts; recovery verbs warn; v = ∞ in every key-set test.
8. **`verify` fails on a stub mismatch (r43 I-3), except a surplus plate §2 sets aside (r44 M-3).** Not RA code, but in merged M10a territory.
9. **`current`'s N follows the "after N days" family (r43 M-1).** Hours or "less than 1 hour", and the warning compares the exact wait in seconds; under one hour the advice reads "refresh each UTXO at once" (r44 N-4).
10. **Registrability wording (r43 I-1, M-3, r44 N-3).** A disputed seat makes the policy display-only, with the message "seat s is fingerprint-disputed: the policy is offered for display only". The refusal and the note name no-fingerprint seats; RA's `NotRegistrable.no_origin` already does. Check the texts.
11. **Rate list (r45 M-7).** 600 s for the no-cold-owner-key text; the hot-path warning's N is v at 540 s (r45 N-6).
12. **"1 epoch ≈ 102.4 days" (r43 M-5).** RA's `delta_duration` doc comment says "≈ 102 days" (`guard.rs:1830`).
13. **Unchanged by master (confirming RA):** E30 placement, E31's "within" closed, E33's print family, E34's rule, and the §7 every-kit lines. Master's heir-test `older(2016)` tie vector refuses (r43 M-6), as RA's `m10a_kit_heir_spends_today_refused` already asserts. E36 is **not** folded on master: L3563 (`andor` Z) and L4124 ("already past") still read as at `5a12acd`.

## Housekeeping

I deleted the worktree's `target/` and `/home/claude/scratch-ra-review/` (the scratch copy, its probe test and the gate logs) after the run. This report is uncommitted.
