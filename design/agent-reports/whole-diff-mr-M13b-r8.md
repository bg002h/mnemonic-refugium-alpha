# Whole-diff review r8: M13b `mr upgrade`, the r7 fold (`38fc6ec..6a0fff5`, toolkit `c9c4baa`)

## Verdict: RED

**1 Important, 0 Critical.** There are also 1 Minor and 1 Nit.

**The fold itself is correct.**
- It fixes r7 I-1, m-1, m-2, m-3, n-1, n-2 and n-3 as reported.
- Every mutation of its fixes fails its row, except the TLV route in the two letter warnings (m-1 below).
- The new single source `identified_keys` and `from_card`'s TLV fallback cannot disagree (§3 below).

**The Important finding is older than the fold.** The implementer's Q3 led to it:
- The hot/cold guardrail never reads a given **md1** card at all.
- So a hot child that fills an md1's seat is issued silently. That holds even when the md1's own Fingerprints TLV, its Pubkeys TLV or `--sibling-keys` proves the match.
- The fold does not cause this. On the Q3 question itself, the fold's `crosscard_impossible` change drops no print in any run that has a hot child (§2).

## Critical

None.

## Important

### I-1 (r8): the hot/cold guardrail skips given md1 cards: a hot child on an md1's seat is issued with no refusal and no print

**Where.**
- `crates/mr-cli/src/create/hotrun.rs` L76-L82: `history()` builds a `HistoryCard` only `if let Some(c) = &g.card`. An md1 has `card: None` (`sibling.rs` L23, L477-L490), so no md1 reaches `cross_card_guard_given` (`create.rs` L1496).
- Nothing else derives the hot child at an md1 seat's path.
- The collision test (`sibling.rs` L753-L808) compares keys only at this card's seats. Its (fingerprint, path) and (letter, path) tests need equal paths.
- The hot seat sits at `m/499'/…`. An md1 seat at `m/48'/…` is therefore never compared.

**Probe.** File removed; copy at `/home/claude/scratch-m13b-r8/zz_probe_r8.rs`.
- The md1: `wsh(multi(2,@0,@1,@2))`, whose seat @2 is child 24/0 of seed A (the `m13a` tag, letter C). It is placed both at the shared path `m/48'/1'/0'/2'` and per seat (`m/48'/1'/2'/2'`).
- The run: `create --template-preset owner-heir --hot @0 --hot-child A:24 --first-hot-child A` (the r7 rows' `oh_hot`). The child is 24/0, fingerprint `10f7771b`, and seat @0 is at `m/499'/1'/32'`.

Results at HEAD (`probe_q3_head.txt`):

| md1 carries | `--sibling-keys` | `--sibling` | `--bundle-card` |
|---|---|---|---|
| (a) Pubkeys TLV for every seat, no fingerprints | none | **exit 0, issued, no line** | **exit 0, issued, no line** |
| (b) Fingerprints TLV (seat @2 = the child's `10f7771b`) | none | **exit 0, issued, no line** | **exit 0, issued, no line** |
| (c) neither | `@2=<seat @2's record>` | **exit 0, issued, no line** | **exit 0, issued, no line** |
| (d) neither | none | exit 0, issued, no line | the same |

- The results are the same for both path layouts.
- `38fc6ec` gives identical results for all 16 runs (`probe_q3_38fc6ec.txt`), so the finding predates the fold.
- Case (d) prints nothing because a hot run always has `--seeds` (see §2).

**Why it is Important.**
- §5c L6136-L6145: "**refuses, with no override**, a hot seed that is the seed of a seat of **any card given with `--sibling` or `--bundle-card`**, by master fingerprint (from that card's Fingerprints TLV), or by its `--sibling-keys` xpub at that seat compared with the hot child derived at that seat's path". An md1 is such a card (§7 synopsis L7945, L7957: `--sibling <mr1|md1>`). It has no hot seat, so every seat is cold.
- Case (b) is spec-literal: the md1's own Fingerprints TLV declares the hot child's master fingerprint at a seat, and the card is issued.
- This is the r6 I-1 / r7 I-1 class, which was graded Important: the build holds the evidence for a no-override refusal and issues the card. It is worse here because not even a letter-only print appears (an md1 has no letters).
- The threat is real. An owner who used a BIP-85 child as a cosigner in an earlier md1 wallet gets that child as a hot key, and every such wallet loses a key to a thief of the hot device.

**The docs claim the opposite.**
- E47 `SPEC_ERRATA_mr_v0_1.md` L2782-L2787 justifies not listing an md1 as "cross-card check not possible" because "the collision test compares its keys with every key of the new card". That is false for the hot child derived at the md1's own path.
- The manual `45-mr.md` L451-L453 (`c9c4baa`) says "a hot child that derives a cold seat's key is refused … whether that key came from `--sibling-keys` or from the card's Pubkeys TLV". That is false for a given md1.

**Fix, with rows.**
- Give each non-set-aside md1 a forward-only history entry:
  - every seat cold, no letters, no child entry, no hot seat;
  - `fingerprints` from its Fingerprints TLV, with `00000000` read as none;
  - `xpubs` = `identified_keys`;
  - `candidates` = `g.candidates()`.
- Then run `seat_holds` / `filled_forward` over it: refuse "hot child <len>/<i> of seed <L> fills md1 <prefix>'s seat @j: …". Refuse the undistinguished-fill group as that group, with no `--hot-on` route (`--hot-on` cannot name an md1).
- The md1 that `upgrade` upgrades must stay excluded: it is set aside, and its hot seat legitimately holds the child.
- Rows:
  - (a), (b) and (c), each as `--sibling` and as `--bundle-card`, in `create` and in `upgrade` (another md1 beside the upgraded one);
  - an unbound undistinguished-fill case;
  - a TLV key of another seed deciding "no" with no line.
- Then correct E47 L2782-L2787 and the manual L451-L457 in lockstep.

## Minor

### m-1 (r8): the TLV route in the two letter warnings has no row

E47 L2730-L2733 says the hot child's letter warning and the letter-reuse warnings read the identified key, TLV included. The code does:
- `hotrun.rs` L540;
- `sibling.rs` L965.

Two mutations drop only the TLV half: `g.identified_keys[j].filter(|_| g.tlv[j].is_none())`, applied at `hotrun.rs` L540 (W1) and `sibling.rs` L965 (W2). Together they fail **none** of mr-cli's 823 tests (`mut/W1+W2.txt`).
- Under W1 the loss is complete:
  - a TLV-keyed seat of the hot child's letter held by another seed now gets no line at all;
  - the guard reads that TLV key and decides "no" silently;
  - the "which set … uses for seat @j with another seed" warning no longer fires.
- Warnings only, so Minor.
- **Fix.** Add one row each: an `mr1` sibling without fingerprints, TLV-keyed, whose seat of the child's letter (or of this card's seat's letter) is another seed. Expect the "another seed" line and not the letter-only form.

## Nit

- **n-1 (r8).** `HistoryCard::from_card`'s TLV fallback (`history.rs` L210, L243-L249) is unreachable from the CLI. Its only caller (`hotrun.rs` L77) passes `identified_keys`, which already holds every TLV key, so G1 alone fails no CLI row. The library rows pin it (G1 fails 4). It is defence in depth, and E47 L2733 says so ("which also falls back to the TLV itself"). Not a defect.

## §2: the implementer's Q3

- **The fold's `crosscard_impossible` change silences no print that stood in for a missed check.**
  - `--hot` requires `--hot-child` (`create.rs` L199, `requires = "hot_child"`; `upgrade.rs` L180).
  - `--hot-child` takes its parent from the seed set (`hotrun.rs` L220-L222).
  - So every run with a hot child has `seeds = true`, and `crosscard_impossible` returns `None` at `create.rs` L2067-L2069 before it looks at any card.
  - The TLV-keyed md1 could only ever be listed in a seedless run. That run has no hot child, which rules out the forward order, and an md1 has no hot seat, which rules out the reverse. Nothing was checkable there before or after.
  - The probe confirms it: case (d) prints nothing at either commit.
- **The "different path" case Q3 asks about is real, but it is I-1 above.** It is not introduced by the fold, and it covers the Fingerprints-TLV and `--sibling-keys` routes as much as the Pubkeys TLV route.
- **Is the refusal owed?** Yes. The build holds the md1's key, or its declared fingerprint, and can derive the match, and §5c's "any card given" makes it a no-override refusal. Hence Important.

## §3: `identified_keys` against `from_card`'s fallback

They cannot disagree:
- `identified_keys[i] = placed[i].filter(identified).or(tlv[i])` (`sibling.rs` L520-L522).
- Wherever `tlv[i]` is `Some`, a placed identified key is `same_key`-equal to it:
  - a bound `@i=` key that contradicts the TLV key is refused (L207-L212);
  - an unbound key goes to a TLV seat only when it equals the TLV key (L250-L257);
  - the fingerprint route refuses a TLV seat (L285-L290);
  - pass 2 and reading C exclude TLV seats (`may`, L307; `all_open`, L362).
- An undecided (candidate) key is therefore never at a TLV seat.
- `from_card` builds its TLV xpub on Testnet and `read_one` on the run's network. Every reader compares public key and chain code only: `history.rs` L313, L346-L347, L945, L1231; `same_key` at `sibling.rs` L106-L108. So the network is moot.
- `keyed_xpub` returns `None` when the paths do not resolve, but `read_one` has already failed on `sc.paths()?` by then.
- A displaced key is impossible, since a contradicting key is refused, not displacing.

## r7 findings: status

Each mutation was applied, run on the two `m13b_fold_r7` binaries, and reverted; outputs are in `/home/claude/scratch-m13b-r8/mut/`.

| Finding | Status | Evidence |
|---|---|---|
| r7 I-1: TLV-keyed `mr1` seats in the guardrail, confirm and `--hot-on` | **Fixed** | G1 (no fallback in `from_card`) fails the 4 library I-1 rows. G2 (no `.or(tlv[i])`) fails `m13a_create_crosscard_impossible_tlv_keyed_md1`. G1+G2 fails all 9 I-1 rows, among them the r7 probe's forms: `--sibling`/`--bundle-card` in `create` and `upgrade`, the reverse order, and confirm/`--hot-on`. These rows are the r7 probe verbatim, and they pass at HEAD. |
| r7 I-1: the letter warnings' TLV route | **Fixed in code, no row → m-1 (r8)** | W1+W2 survive the whole mr-cli suite |
| r7 I-1: `crosscard_impossible` | **Fixed** | C1 fails `m13a_create_crosscard_impossible_tlv_keyed_md1`. Neutral in effect (§2). |
| r7 m-1: `f47ad59` without a row | **Fixed** | F3 fails `m13b_fold_r7_f47_fp_both_named` |
| r7 m-2: Z4 and Z7 without rows | **Fixed** | Z4 fails `m13b_fold_r7_reverse_zero_record_only_seat`; Z7 fails `m13a_create_letter_reuse_zero_record_this_side` |
| r7 m-3: "§9 Q38" | **Fixed** | No citation is left anywhere in code, tests, E47, E48, FOLLOWUPS or the manual. Five remaining mentions (TRACE L2589 and L2873, errata L2712, L3195 and L3421, FOLLOWUPS L583, L592 and L594) quote the retired citation as history, and each names E29 plus the build's reading. |
| r7 n-1 | **Fixed** | N1 fails `m13b_fold_r7_named_hot_fp_false` |
| r7 n-2 | **Fixed** | F5 fails `m13b_fold_r7_filled_hot_and_cold_seat_text` |
| r7 n-3 | **Fixed** (commented as a guard) | `sibling.rs` L393-L395 |

## Adversarial checks on the whole fold

- **Allowlist.** The fold adds no format string, print, write or exit. It renames a field and widens its content. No refusal or warning text changed, and every one still goes through `Failure` → `public_text` → the `out.rs` sink. No key text, user fingerprint or secret is printed. (A hot child's public test-seed words appear only on the seed-print channel of the probe runs.)
- **Exit codes.** Unchanged. There is no new `Failure`, and the closed exit-2 list is untouched.
- **Windows line endings.** The new rows use single-line `has`/`lacks` needles, which normalise `\r\n` via `m13a_common::lines`. Fine.
- **TRACE recount, by independent parse** (8-cell rows, escaped pipes honoured, RETIRED rows excluded):
  - Total **1,569**: D 95, P 358, W 64, O 298, F 196, V 192, A 366.
  - M13a 294 (P 111, O 94, F 53, W 16, A 15, V 5); M13b 152 (P 44, A 25, O 20, F 53, V 6, W 4).
  - This matches the Counts table, and no row name is duplicated.
  - By exact name against the captured run: M13b 152/152, M13a 294/294, M12 140/140, M11 229/229.
- **E47, E48 (6) and (14), FOLLOWUPS `mr-spec-errata-e47/e48`, and the manual (`c9c4baa`)** agree with the code and with each other for `mr1` cards. The exception is the md1 claims in E47 L2782-L2787 and the manual L451-L457 (I-1).

## For the spec thread

- **The Pubkeys TLV route in §5c.** The build treats a given card's Pubkeys TLV key as its seat's identified key: forward, reverse, confirmation and `--hot-on`. §5c's route lists (L6139-L6150, L6159-L6161, L6511-L6515) name only the Fingerprints TLV and `--sibling-keys`. The reading is sound and fail-safe, but it needs a ruling.
- **`00000000` against E29.** The build reads a declared `00000000` as "no fingerprint" in placement, collision, the history readers and letter reuse, and says so as its own reading beside E29 (L2900 governs what a card declares). This is fail-safe, as r7 found. Still for a ruling.
- **The md1 in §5c's "any card given".** The spec should say explicitly that a given md1's seats are all cold for the forward order, and that the reverse order and `--hot-on` do not apply to it (no hot seat, no child entry). This ties in with I-1.
- **The scope of the "cross-card check was not possible" print.** It can only appear in a run without `--seeds`, which has no hot child. For an md1 (no hot seat) there is then nothing it could have checked. The spec may want to say whether the print is meant for such runs at all.

## Gates

Each was captured once under `/home/claude/scratch-m13b-r8/`; nextest is not installed.
- `cargo test --locked --workspace --no-fail-fast`: **1,636 passed, 0 failed, 1 ignored** (`workspace.txt`).
- `cargo fmt --check`: clean.
- `cargo clippy --locked --all-targets -- -D warnings`: clean (`clippy.txt`).
- `bash ci/repro/vendor-freshness.sh`: OK.
- Mutations: `mut/summary.txt`, `mut/W1+W2.txt` and `mut/*.txt`. Probes: `probe_q3_head.txt`, `probe_q3_38fc6ec.txt`.
- **Tree.** `git status` is clean. The probe file is removed from the repo; a copy is at `/home/claude/scratch-m13b-r8/zz_probe_r8.rs`. The `38fc6ec` source checkout was reverted with `git checkout HEAD --`. Nothing was committed or pushed.
- **Binaries.**
  - Removed: the probe binary, and the 53 per-package (`-p`) test binaries the mutation runs duplicated.
  - Disk is at 8.3 GB free. It dipped to 2.2 GB mid-run, so the first clippy attempt was stopped and re-run after the cleanup.
  - `target/debug/mr` was last linked under mutation W1+W2. The source is clean, and the next `cargo test` rebuilds it.
- No background processes are left running.
