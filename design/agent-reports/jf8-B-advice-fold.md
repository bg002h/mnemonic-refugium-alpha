# JF8 Part B: advice-lens review fold (implementer's report)

Input: `design/agent-reports/whole-diff-mr-JF8-B-r3-advice.md` (C=0 I=1 M=3 N=1), persisted at `3b462c33`.
Rulings applied: spec PR 64 item (9) (origin/master `9dc47c4f`, read only, not merged), and the M-1 ruling, final as spec PR 65 (head `72a9a83a`, reviews r253-r255; first given as spec thread 4 at `e34c80c1`).

## Shas

- Refugium `jf8b`: base `3b462c33`.
  - `8f61d224`: code and tests.
  - `69ebabcf`: TRACE, E58 and FOLLOWUPS.
  - This report is committed after them.
- Toolkit `jf8b`: base `85b96273`.
  - `73566ead`: the manual, in lockstep.

## Gate and Core

The gate (`mr-gate`, final run) passed every step:

| Step | Exit | Detail |
|---|---|---|
| fmt | 0 | |
| nextest | 0 | 3188 passed, 31 skipped |
| doctest | 0 | |
| clippy | 0 | |
| rustdoc | 0 | |
| vendor | 0 | |

Other checks:

- **Core rows** (`scripts/regtest-spend/run.sh` with bitcoind 31.1): exit 0, 31 of 31 passed.
- **New rows by exact name**: 13 of 13 matched and passed.
- **Manual lint** (`make lint`, with the binaries named in the brief): exit 0.
- **Vectors**: `mr vectors --out` into a fresh directory, then `diff -r` against `crates/mr-codec/tests/vectors`, is identical. Nothing was re-pinned.
- **TRACE**: re-summed by script. The JF8 row went from 25 to 38. The Total went from 2,497 to 2,510 (P from 893 to 906). Each phase row's columns sum to its Rows, and the columns sum to the Total. All 47 `jf8_` test fns are TRACE rows.
- **m9_guard**: no new Error variant.
- **m13a bans**: no banned construct in the new non-test code.

## RED evidence

The 13 rows in `crates/mr-cli/tests/jf8_b_advice.rs` were run against the base source, with the source reverted and the tests kept.

- 12 of 13 failed, each on its own text:
  - the bag-step rows got the old "`--from-md1 MD1` (XPUB, PATH and FP …)" form.
  - the fps-added row got the old `--privacy-preserving` form. This is the same defect class as M-1, found on a second fixture.
  - the `00000000` row panicked parsing the old placeholder `XPUB`.
  - the M-2 rows got the old "11.0 years" and "30 days" texts.
  - the M-3 mixed row lacked the new clause.
- `jf8_badv_m3_fps_added_note_names_no_seat_and_the_md1_alone_remints` is a control. It passes on the base by design.

## Finding → change

- **I-1 → spec PR 64 (9), as worded.** `kits.rs` `bag_step` now prints the `upgrade` clause filled in, one command per keyed seat. Example: "the plate of seats @0 and @1, which that set's (0, 0) md1 keys, with `mk encode --xpub <md1's xpub> --origin-fingerprint <fp> --origin-path "<path>" --policy-id-stub STUB` for seat @0 and … for seat @1, filled in from that md1, STUB as above".
  - STUB stays a placeholder, as the spec's "STUB as above" reads.
  - No output names `--from-md1` any more, so §2's "one string only" holds with no further text.
  - `bag_step` now returns `Result`.
- **M-1 → spec PR 65.** On a card with fingerprints, FP is `card_fingerprint`, else `fingerprint`, the same value the kit plate lines print. `--privacy-preserving` is printed only on a `--no-fingerprints` card, whatever the md1 declares.
  - The `KitSeat::card_fingerprint` doc comment is updated.
  - **The md1's declaration, where the code still reads it** (reported as the M-1 ruling asks):
    - `card_fingerprint` is the md1's own declared value when the md1 has a Fingerprints TLV. The card carries that TLV verbatim, so it is also the card's value. Nothing in `bag_step` goes past these two fields.
    - `KitCard::md1_no_fingerprint` is still read from the md1 (`u.md1.fingerprints` and `u.md1.fingerprint(i)`). Only the M-3 re-mint note uses it, never `bag_step`.
- **M-2.** `within_scan_refusal` spells M and N as `--min-lead` takes them:
  - `current`: `11.0y`, `25d`, `5h`.
  - `address` and `member`: whole days with a `d` suffix (`4000d (the longest is 3924d)`), through the new `Query::min_lead_days`.
  - The "none" and "less than …" forms are unchanged.
- **M-3 (small and true, so fixed).** `remint_upgrade_keys` adds "and of seat @0, which that md1 keys but declares no fingerprint for while the card carries one".
  - The seat set is computed from the *printed* md1. When the input md1 has no TLV, `upgrade` adds a full one, and that md1 alone re-mints. The control row checks this.
  - No FOLLOWUP is needed.
- **N-1 (trivial, folded).** The `--hot-on` note's tail now reads ", and add `; tried, not used: A/12/0` to it".

### Re-pinned rows

| Finding | Rows |
|---|---|
| I-1, M-1 | `jf8_pr63_2_upgrade_bag_step_quotes_path`, `jf8_pr63_2_upgrade_nofp_md1_prints_privacy_preserving`, `jf8_pr63_2_upgrade_mixed_md1_names_each_form`, `jf7_r7_21_bag_step_offers_from_md1_only_for_keyed_seats` |
| M-2 | the five `jf8_pr63_6_*` rows, `m11_current_ends_within_heir_scan_refused`, `m12_fold_current_refusals_before_run_end` |
| N-1 | `jf8_pr63_10b_hot_on_record_run_note_lists_its_tried_children` |

Spec PR 65 item 3 (retarget two tests to a `--no-fingerprints` card) needed no change: both named rows already run on a `--no-fingerprints` card.
- `jf8_pr63_2_upgrade_nofp_md1_prints_privacy_preserving`.
- `jf8_pr64_9_nofp_card_prints_privacy_preserving_at_every_keyed_seat`.

The own-seed clause at a declared `00000000` seat is not built. It is the spec's to write (FOLLOWUPS `mr-bag-own-seed-zero-fingerprint`).

## Advice followed literally

### The bag step's `upgrade` clause

Procedure:
1. STUB from `mr decode`, which printed `21b2400b` on the mixed fixture.
2. Each printed command run under mk 0.13.0, as printed, in bash, zsh, fish and dash (0.5.13.5).
3. The plates given to `mr verify --keys`.

In every case `verify` exited 0 with "verify: passed", and each seat was "confirmed by the Pubkeys TLV".

| Fixture | Origin printed |
|---|---|
| `Up::new(OH).fully_keyed()` | `--origin-fingerprint 472e815c` / `bb5fc9ca` |
| `md1_fps = false` with `--no-fingerprints` | `--privacy-preserving` at both seats |
| mixed (no md1 fingerprint at @0; record `472e815c`) | `--origin-fingerprint 472e815c` / `bb5fc9ca` |
| spec PR 65 (a): no md1 TLV, card adds it from the records | `--origin-fingerprint 472e815c` / `bb5fc9ca` |
| spec PR 65 (b): md1 declares `00000000` at @0, seed A given | `--origin-fingerprint 00000000` / `bb5fc9ca` |

- Row `jf8_pr64_9_printed_commands_followed_literally_pass_verify` asserts this for all five fixtures:
  - It runs the command under mk-cli through `sh -c` when the binary is present (`MR_TEST_MK_BIN`, else `/scratch/cache/ci-tools/bin/mk`).
  - It always mints in-process with mk-codec from the same flags, and asserts the two outputs are identical.
- Row `jf8_pr64_9_mixed_md1_declarations_form_is_refused` covers M-1's counter-case: the md1-declaration form (`--privacy-preserving` at @0 on the mixed card) mints a plate `mr verify` refuses ("carries no origin fingerprint, and this card declares fingerprints").

### The scan refusal (M-2)

- `current --min-lead 4000` prints `11.0y (the longest is 10.7y)`. Giving back `--min-lead 10.7y` answers epoch 7.
- With the default, it prints `30d (the default) (the longest is 25d)`. Giving back `25d` answers.
- `address` and `member` (`--min-lead 4000`) print `4000d (the longest is 3924d)`. Giving back `3924d` prints the `mr current … --lead L … --min-lead 3924` line. Run with L filled in, that answers epoch 7, and the verb then hands out at epoch 7 with exit 0 (seat checks given).

### The re-mint note (M-3)

On the mixed fixture, bob's sheet was followed: the printed md1, `--keys "@1=[bb5fc9ca/48'/1'/1'/2']<xpub>"` and the listed flags.

- **Without seat @0's key**: refused, "seat 0: no master fingerprint known".
- **With seat @0's kit plate added**, which the new clause asks for and bob's bag holds (minted by mk 0.13.0 from the kit line, `--origin-fingerprint 472e815c`): the same set id `34d0e390a6e4676a` and digest `f5698981c207e2a1`.
- **On the fps-added card**: the printed md1 alone re-mints `cbbd4ae3c097d43c` / `a4fbb701f0a0b482`.

## Spec-thread items

These are in E58 "Part B: advice-lens review fold" and FOLLOWUPS `mr-jf8-b-advice-thread-items`.

- **ST-B4 (M-2)**: the scan refusal is spelled `11.0y`, `25d`, `5h`, and whole days `4000d` in `address` and `member`. §7 `current` L20314-20325 and the PR 63 entry quote "11.0 years" and "25 days".
- **ST-B5 (N-1)**: the build's tail is ", and add `; tried, not used: …` to it". §5c L14091-14094 has "…, as its tried, not used children".
- **ST-B6 (M-3)**: the re-mint note's added clause for seats the md1 keys with no fingerprint. §7 kit notes L18024-18026 has no such clause.
- **ST-B7 (I-1)**: the joined form "… for seat @0 and … for seat @1, filled in from that md1, STUB as above", which the spec does not quote.
- **M-1 is not a divergence.** It is built to spec PR 65 (72a9a83a). E58 cites it, and reading 1 of the Part B readings (one clause per form) is marked superseded.
