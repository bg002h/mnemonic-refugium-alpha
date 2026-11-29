**Journeys Critical fix review r2: GREEN (0C, 0I, 3M, 4N)**

(Persisted verbatim by the build thread.)

Scope: refugium `25d3e1f..05e4886` (RED `9b93497`, GREEN `31a95e7`, docs `05e4886`) and toolkit `9d272c4..ee16bd7` (`45-mr.md`).

All three r1 Important findings are closed:
- **I1:** a wrong hot parent is refused in every hand-out verb, with or without the bundle entry `A:84:0`, on a plate or record.
- **I2:** a swapped seat map at a keyed seat is refused in `verify`, `member` and `address`, and warned of in `export` and `--for-spend`.
- **I3:** built as option A, pending the owner.

I found no wrong seed or passphrase of a seat's letter or the parent's letter that still exits 0. What remains is three Minor and four Nit findings: one false refusal with a wrong diagnosis, and doc and manual accuracy. None of them puts funds at risk.

To find these I ran throwaway probes in `crates/mr-cli/tests/zz_r2_probe.rs`. I deleted the file and its `target/debug/deps` artifacts afterwards. `git status` is clean, and `target/debug/mr` was rebuilt from the repo at HEAD.

## Critical
None.

## Important
None.

## Minor

**m1. Another card's seed that shares one of this card's letters is falsely refused, and the text blames a wrong seed.**
- **Where:**
  - `crates/mr-codec/src/seating.rs`, `Seater::extra_seeds`: the `SeedNotHotParent` branch, and the seat-letter branch that gives `SeedFillsNoSeat`.
  - `crates/mr-codec/src/error.rs`, the texts of those two errors.
  - E50 reading 2, last paragraph.
- **What:** each of these runs exits 1:
  - **P4x:** `verify --seeds A,B,C,B′ --keys <plates>`, where B′ is a sibling card's seed of letter B. With fingerprints, `member` and `address` give the same text: "seed 4 (letter B, fp …) derives no seat's key: a wrong seed or a wrong passphrase? drop it or fix it". Without fingerprints it is "seat 1: seed 4 and plate 2 give different keys".
  - **H2, H4:** on the hot owner-heir card, the heir gives the right parent (or just the plates) plus another card's seed of letter A. `verify`, `member` and `address` refuse with "has the hot entry's parent letter, but its child 24/0 gives no seat's key: a wrong parent or a wrong passphrase?". This happens even when the right parent has already filled the hot seat (H2). Spec L6237ff names this case outright: "the heir may hold another seed of that letter, for another card".

  The refusal itself is unavoidable. A different seed of the parent's letter looks exactly like I1's wrong parent, and a same-letter seed looks exactly like a wrong seed, so it fails closed. The problem is the text. E50 also claims "The closing checklist's '--seeds <the seeds you hold>' works unchanged: another card's seeds are warned of". That holds only when the other card's letters differ from this card's. `create` warns about letter reuse but does not prevent it.
- **Fix:** in `verify`, `member` and `address`, add "or another card's seed of letter <L>? verify each card with the seeds of its own seats" to both texts. Narrow E50's checklist claim to seeds of distinct letters, and record this limit for the owner.

**m2. E50 misstates r1's recommendation and leaves out option A's residual.**
- **Where:** `design/SPEC_ERRATA_mr_v0_1.md`, E50 reading 2: "the build carries **option A**, the recommended one".
- **What:**
  - r1 recommended keeping it fail-closed (option B, "Recommend: keep it fail-closed"). It offered A only as "a softer alternative … the owner's pick".
  - E50 also never states what A gives up. In probe Na, `verify --seeds A,<wrong seed of letter D>,C --keys <plates>` prints "verify: passed" and exits 0, with fingerprints and without. `member` hands out the descriptor and `address` prints an address. The only sign is "seed 2 … fills no seat of this card: not checked here; verify it with its own card".
  - A wholly wrong seed has a random letter. On a 3-letter card it lands on a letter no seat uses 13/16 of the time, so beside any one checked seed it passes. This is J2's unrelated-seed shape inside multi-seed runs.
  - Single-seed runs stay closed by `NoSeedChecked` (probes Na2 with one seed, LN2, and `jf_verify_unrelated_seed_refused`).
  - A wrong passphrase or a wrong non-first word keeps the letter and is refused (probe WP).
  - For a mis-engraved backup the exposure is small. An ms1 plate's checksum catches the error. For words, it needs the first word wrong, the BIP-39 checksum still valid, and the new letter outside the seat map: roughly 0.4% for 12 words.
- **Fix:** say r1 recommended B, and add the Na residual and these odds to E50 so the owner decides with them in view. This is not a build defect: option A was built to the recorded design.

**m3. The manual (`45-mr.md`, "Keys and seeds") does not match the code in three places.**
- **Where:** toolkit `ee16bd7`, `docs/manual/src/40-cli-reference/45-mr.md`, about L93–L105.
- **What:**
  - It says that when "none of them fills a seat or agrees with what fills it, `verify`, `member` and `address` refuse the run". The code, E50 and `no_seed_checked` exempt a run whose seeds are all named by the bundle list: probe LN, `verify --seeds D --keys <plates>` with `D:84:0`, exits 0.
  - "A seed of a letter no seat of this card uses is not refused" needs "other than the hot entry's parent letter". That seed is refused, as the list above it in the manual says.
  - The bundle-named line ("… fills no seat: the bundle list names letter <L>; …") is not printed by `export` (probe LN export). The manual implies every verb prints it.
- **Fix:** reword those three sentences. The manual does correctly describe option A as current behaviour pending the owner's ruling.

## Nit

- **n1. `create` asks its questions, then refuses an unnamed seed.** In probe C6 (`--hot @0` plus an unnamed seed D), it asks for the device name before the refusal. Move `unnamed_seeds` before `hotrun::plan` so the run refuses before asking (`crates/mr-cli/src/create.rs`, `run_numbered`).
- **n2. E50 reading 1 is stale.** It still says "(the text says "plate" for a record too, as before: FIXLIST minor J4 F11)". N3 fixed that in this fold. FOLLOWUPS `mr-journeys-critical-wrong-seed-passes` also reads "Status: resolved 8ee5c19" while the owner's A/B choice is still open; consider "resolved pending owner ruling".
- **n3. One swapped-map diagnosis in `verify` is unhelpful.** In probe P1c, `@0` is keyed and swapped with plated `@1`, only seed B is given, and the card has fingerprints. `verify`, `member` and `address` fail with "seat 0, letter B: no given seed has its fingerprint", the r34 M-3 text, rather than (e)'s seat-map text. `export` and `--for-spend` do name the swap. It fails closed, so this is diagnosis only.
- **n4. The I2 refusal in `a0` fires in every verb outside the recovery verbs.** That includes `create`, `upgrade` and `decode` when the library seats them, but the comment and E50 say "`verify`, `member` and `address`". This matches the existing (e) in `Seater::e` and (a0)'s mismatch list, which includes `create` and `upgrade`. No CLI path reaches it: CLI `decode` takes no seeds, and `create`/`upgrade` do not call `seating::seat`. So it does not conflict with the spec at `94d3854`. Align the comment.

## Answers to the brief

1. **Option A exploitability:** see m2. A wrong seed whose letter is outside the seat map passes beside one checked seed. A seat-map letter typo is caught:
   - at `create` (C7: "`--seat-map` says letter D, but seed 2 … has letter B");
   - in `verify`, by (e) with fingerprints or `SeedLetterNotSeat` without.

   A typo in a seat whose seed `create` never saw (C8) is a limit that existed before this fold, and (e) covers it.

   **Legitimate flows:**

   | Flow | Result |
   |---|---|
   | Creator's all-seeds run, sibling seed D, with fingerprints and without | passes with a warning |
   | `held` bundle entry (P4h) | passes with a warning |
   | Heir with plates (H3) | passes |
   | Right parent (H1) | passes |
   | Co-signer with a record | passes |
   | Lightning seed named by the bundle (LN) | passes |
   | L5560 same-seed vector | passes (suite) |
   | Upgrade fixtures | pass (suite) |
   | Same-letter seed of another card | refused, see m1 |

   **`NoSeedChecked`:** the implementer's reading holds. Bundle-named seeds do not count: LN passes, while LN2 (one bundle-named seed plus one seed nothing names) is refused. This matches E50. The manual does not (m3).
2. **M1 refusal in `create`:** refusing is right, per L7352 ("a parent that no role lists is refused"; `create` mints). These still mint:
   - C1: a cheap wallet whose parent E fills no seat, listed by a role and named by the hot entry;
   - C4: a Lightning seed with `--bundle-account D:84:0`;
   - C5: the hot parent of the hot owner-heir card.

   C2, a role listing D with no bundle entry, was already refused by the role check before this fold, so the text's "name it with `--bundle-account`" is the right remedy. C3, an unnamed seed beside a `held` entry, is refused, which is correct: `held` needs no given seed at `create`.
3. **I2 in `create`/`upgrade`/`decode`:** consistent with the spec; see n4.
4. **Allowlist and exit codes:** every new text names only position, letter, the 8-hex fingerprint, seat, plate or record, and `<len>/<i>`. A grep of the probe logs found no passphrase. Every refusal exits 1; `export` and `--for-spend` exit 0 with warnings. The exit-2 results in my first P1/P1b run were my own probe's mistake: I passed `--set-id` to verbs that don't take it. They were rerun correctly.
5. **Old tests changed in GREEN:**
   - `m10a_seat_by_letter_no_search` and `_extra_seeds_shared_letter_ok` go back to passing in `verify`, as L6405 says, now asserting the option-A warning.
   - `m10a_seat_seed_plate_once` gains `kind`.
   - `m9_guard` gains the new variants.

   All are justified, and none hides a regression.

## Status of r1 findings

| r1 | Status |
|---|---|
| I1 | Resolved: `jf_seat_hot_parent_letter_not_exempt` and `jf_verify_hot_parent_named_letter_refused`; Q1 re-probed, H6 with fingerprints and without. False-refusal text: m1 |
| I2 | Resolved: P1 and P1b refused in `verify`/`member`/`address` and warned in `--for-spend`/`export`, with fingerprints; without fingerprints they fail closed as (c) or (a0) mismatches |
| I3 | Built as option A, pending the owner (m2); text and checklist question in m1 |
| M1 | Resolved (Q3, C3, C6); see n1 |
| M2 | Resolved: `HotParentSharedLetter`, library row |
| M3 | Resolved: no hint for an unmatched seed. A (c) seed on a card without fingerprints keeps the hint, by design |
| M4 | Resolved, but new drift (m3) |
| M5 | Correctly kept and recorded as a known limit (L6201); P9 shows the set-aside line |
| N1 | Resolved (sorted) |
| N3 | Resolved ("record k"); E50's stale sentence is n2 |

## Suite
- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`, captured once to `/home/claude/scratch-crit-r2/suite.log`: **1,709 passed, 0 failed, 29 ignored** across 100 result lines, exit 0. This matches the expected figures.
- JF rows by exact name (`--exact`): `jf_seating` 12 of 12, `jf_wrong_seed` 17 of 17. The 29 names run in the suite equal the 29 TRACE names, and each `fn` is defined exactly once.
- `cargo fmt --check`: clean (after removing the probe file).
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- **TRACE recount:** I parsed 8-column rows, kept escaped `\|` inside a cell and excluded RETIRED rows.
  - **Total 1,642:** P 394, W 72, O 326, D 95, F 196, V 192, A 367. This matches the TRACE table.
  - **JF 29:** P 18, W 6, O 5.
  - All 29 quotes appear verbatim on their cited lines at `94d3854`.
- **Logs:**
  - `/home/claude/scratch-crit-r2/probe1.log`: Na, Na2, Na3, P9, P4h, P4x, LN, LN2, ALL, WP, H1–H6.
  - `/home/claude/scratch-crit-r2/probe2.log`: P1, P1b, P1c, C1–C6.
  - `/home/claude/scratch-crit-r2/probe3.log`: C7, C8.
  - `/home/claude/scratch-crit-r2/jf_exact.log`, `clippy.log` and `fmt.log`.
  - `/home/claude/scratch-crit-r2/spec.md` is the spec extract I quoted from.

Files cited:
- `/home/claude/refugium-build/crates/mr-codec/src/seating.rs`
- `/home/claude/refugium-build/crates/mr-codec/src/error.rs`
- `/home/claude/refugium-build/crates/mr-cli/src/create.rs`
- `/home/claude/refugium-build/design/SPEC_ERRATA_mr_v0_1.md`
- `/home/claude/refugium-build/design/FOLLOWUPS.md`
- `/home/claude/refugium-build/design/TRACE_mr_v0_1.md`
- `/home/claude/mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md`
