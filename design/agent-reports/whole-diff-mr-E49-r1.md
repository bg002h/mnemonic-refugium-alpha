**E49 build review r1: GREEN (0C, 0I, 2M, 2N)**

(Persisted verbatim by the build thread.)

Scope: `c71de18..d83aae2` on `claude/project-thread-o0042a`. I made no edits. Logs are in `/home/claude/scratch-e49-review/` (`suite.log`, `row.log`, `clippy.log`).

## Summary of checks

1. **Printed sentence against spec §7 `address`, 94d3854 L10226-L10232.** The `format!` in `crates/mr-codec/src/handout.rs` `migrating_lines` (L578-L581) matches the spec's quoted line word for word once `<keys>` is filled, from "if you are migrating: …" through "… `mr current --slot <it>`".
   - `<keys>` is filled by `paths::keys_text`, which gives `@0` for one key and `@0, @2` for several.
   - The text has no plural or singular branch, and the spec has none either. "that path spends", "keeps the path of <keys>" and "<keys> fills no seat" are all fixed text, so the one-key and several-key cases follow the spec equally.
   - The old "{k}' path" is gone.
2. **TRACE quotes and line numbers.** Both are correct at 94d3854.
   - Row `m11_address_open_refusal_slot0_paths` cites L10226, and the spec line there starts "if you are migrating: this row locked or switched off the path of". The row's quote matches the spec once line breaks are treated as spaces, and so does its "keeps the path of <keys> locked or `off` (a marked row qualifies only if it does)".
   - "was L8408" is correct at 9c0dc44, the TRACE's base anchor.
   - The build log's "L10226-L10232" covers exactly the paragraph from the quote's start to "when there is one."
   - A per-row re-anchor has precedent (TRACE L2578 and L2609, the Q39 fold).
3. **Old text elsewhere.** No code, test, help text or manual prints or pins the old wording.
   - Grep for `' path locked`, `}' path` and `<keys>' path`: the only hits are historical design records (FOLLOWUPS "What", the spec's E49 note at L2954, the TRACE logs, SPEC_ERRATA E49 (5), FOLD-e49, REVIEW-mr1-r79 and r32).
   - The toolkit manual's `45-mr.md` (L198-L205) paraphrases the open refusal and quotes neither wording.
   - The manual's `decode` paragraph (L98-L101) already describes the seat-fingerprints line as E49 (a) has it.
4. **Spec diff `c71de18` → `94d3854`.** I found nothing else the build lacks or contradicts.
   - **(a) `decode`:** `crates/mr-cli/src/decode.rs` `fingerprints_line` (L135-L151) prints exactly the spec's forms: "seat fingerprints (the Fingerprints TLV): @0 <8 hex>, …", "@i none", "@i none (00000000)", and "seat fingerprints: none (the card has no Fingerprints TLV)". It runs over the stored seats and is called right after the seat-map line (L61-L62), as "after the seat map" requires. `m14_decode_seat_fingerprints` is not ignored and pins all four forms.
   - **(c) `current`:** In `crates/mr-codec/src/current.rs` (L270-L298), `ENDS_WITHIN_SCAN` fires when `slot.lead(top) < min_lead`, with `top` = min(last, e_hi). `Slot::lead` is documented as non-decreasing in e (§5), so `lead(top)` is the best lead within e_hi. That is the spec's condition, which E49 (c) says stands.
   - **(b) §7a step (2):** In `m14_regtest.rs`, `achieved_lead_days` (L1076) reads "lead N.N years: …" as floor(N.N × 365.25) days, and the test reruns at L' (the refusal's), at that lead achieved, or at `HORIZON` (L1472, L1504-L1513). This matches the spec's "*default*" reading. `years_down` truncates to tenths, which is the "as `mr` rounds the years".
   - **(d) Core multipath:** prose and §9 Q4 only. `m14_regtest_core_split_chain` is unchanged.
   - **(f) release-note citations:** these are parenthetical citations in the spec. The build's `export` prerequisite text (`export.rs` L732) leaves out the spec's citations, as it already left out "r25 N1", so nothing changes.
   - **(g) `member --for-spend` help:** the build's own text, already shipped.
   - The §7a lost-device sentence and "Rehearse before mainnet" are not printed by any verb (grep `lost children`, `unproven`, `29.4`: none in `src`).
5. **Merge and FOLLOWUPS.**
   - Merge `ff4d1e7` has parents `c71de18` and `24472a5`. `git diff --stat c71de18 ff4d1e7` is identical to `git diff --stat 6b261a9 24472a5` (merge-base to master: the spec plus three agent reports).
   - `git diff 24472a5 ff4d1e7` over those four files is empty, so the spec at HEAD equals 94d3854's (`git diff 94d3854 d83aae2 -- design/SPEC_refugium_mr1.md` is empty). There are no conflict markers.
   - RED `0f9402d` touches only the test, and GREEN `117d03e` touches only `handout.rs` plus the TRACE row.
   - The FOLLOWUPS entry `mr-spec-errata-e49` keeps the standard field shape (Surfaced / Where / What / Why deferred / Status / Tier).

## Critical
None.

## Important
None.

## Minor

**M1. SPEC_ERRATA E49 still says it is open, and its item 5 is out of date.**
- Where: `design/SPEC_ERRATA_mr_v0_1.md` L3674 ("**Status at `bb1c05b`: open**, for the spec thread") and L3744-L3748 (item 5: "The build keeps the spec's text").
- What: FOLLOWUPS now says resolved and the build prints the new text, but the errata entry still records E49 as open and says the build prints the old text. Precedent: E45 (L2111) and E46 (L2393) each gained a "**Status at `<sha>`: folded** (spec PR …, FOLD-eNN, reviews …; merged into the build branch at …; FOLLOWUPS … resolved)" line above the original status when they were folded. E47 and E48 did not, so the precedent is mixed. Even so, an errata reader is now told the opposite of the build's state. The file's header block (L3-L11) also has no note for this build.
- Fix: add a status line above L3674, for example "**Status at `d83aae2`: folded** (spec PR 22, head `94d3854`, `agent-reports/FOLD-e49.md`, reviews r79 and r80; merged to master at `24472a5`, into the build branch at `ff4d1e7`; FOLLOWUPS `mr-spec-errata-e49` resolved). (1)-(4) and (6) matched the build; (5) built test-first (RED `0f9402d`, GREEN `117d03e`). The text below is the erratum as filed."

**M2. The row tests one key only, and pins only part of the line.**
- Where: `crates/mr-cli/tests/m11_address.rs` L222-L239.
- What: The test pins the line up to "keeps the path of @0 locked or `off`", then separately pins "take that row's epoch from `mr current --slot <it>`". Nothing pins the middle, "(a marked row qualifies only if it does), or to a card on which @0 fills no seat;". Nothing tests the several-key rendering either. E49 (e)'s stated reason for the change is that the new text "reads right for one key or several", yet no test drives a path whose `<keys>` has more than one key (`keys_text` gives `@0, @1`). This gap predates E49 and is not a regression.
- Fix: pin the full line with one `has` (or an exact-line match). Add a case whose locked slot-0 path holds two or more keys, for example a 2-of-2 owner path with `add-wait … open`, and pin its rendered `<keys>`.

## Nit

**N1. Grammar for several keys (the spec's text, not the build's).**
- Where: spec 94d3854 L10229-L10230; `handout.rs` L580.
- What: With several keys the line reads "… or to a card on which @0, @1 fills no seat". The verb is singular, the list has no "and", and for several keys "fills no seat" is ambiguous between each key and any key. The build matches the spec exactly, so this is not a build defect. E49 (e) addressed only the possessive.
- Fix: none in the build. If wanted, raise it with the spec thread (for example "on which none of <keys> fills a seat").

**N2. FOLLOWUPS status format.**
- Where: `design/FOLLOWUPS.md` L603.
- What: Sibling resolved entries (L585, L594) record "(merged into the build branch at `<sha>`)", and this status omits `ff4d1e7`. It also numbers items with the errata's (1)-(6), while the TRACE build log (L2941-L2943) uses the spec's (a)-(g). The mapping is (5)=(e) and (6)=(g); spec (f) has no errata number. Each is consistent on its own, but readers have to map between them.
- Fix: add "merged into the build branch at `ff4d1e7`". Optionally write "(5) (spec (e))" so the two numberings line up.

## Suite

All runs used `CARGO_INCREMENTAL=0` and the default dev/test profile (opt-level 2), never `--release`, with nothing under /tmp. nextest is not installed.

- `cd /home/claude/refugium-build && CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast > /home/claude/scratch-e49-review/suite.log 2>&1`
  - Exit 0.
  - Summed over all 98 `test result:` lines: **1,679 passed, 0 failed, 29 ignored**, as expected. No `FAILED` and no `panicked`.
  - In the captured run, `test m11_address_open_refusal_slot0_paths ... ok` appears **1 of 1**.
- TRACE row by exact name: `CARGO_INCREMENTAL=0 cargo test --locked -p mr-cli --test m11_address -- --exact m11_address_open_refusal_slot0_paths`
  - Exit 0: "1 passed; 0 failed; 0 ignored; 36 filtered out", so **1 of 1** matched.
- `cargo fmt --check`: exit 0.
- `CARGO_INCREMENTAL=0 cargo clippy --locked --all-targets -- -D warnings`: exit 0, no warnings.
- Disk after the runs: 4.0G free on `/`.
