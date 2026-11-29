# Whole-diff review r1: spec PRs 51 and 52 build (`bb1d6b8..c7eb6f0`)

Reviewer: independent adversarial execution review (Claude Opus 5.5), 2026-10-05.

Scope: `bb1d6b8..c7eb6f0` in `mnemonic-refugium` (`af0b1f4` build, `c7eb6f0`
TRACE), toolkit `73bdd85` (`docs/manual/src/40-cli-reference/45-mr.md`), and
the Minors fold commits `c0be24f` and `46527d0` where PR 52 now governs them
(the unneeded `--accept-typed-letter` texts, `upgrade --open-slot`).
Spec: `design/SPEC_refugium_mr1.md` at HEAD (`9d820cd` text), §4 entries
L5218 and L5406 with their Build impacts, §5a L8360-8415, §5b L8816-8825,
§6 L13025-13047, §7 *Spending cost* L15601-15706, §7 `create` L14670-14700,
§7 `verify` L16400-16500.

## What was verified

- **Full suite**: `cargo test --locked --workspace --no-fail-fast` at
  `c7eb6f0` (debug profile, as instructed): 2,822 passed, 0 failed, 31
  ignored, exit 0.
- **Cost figures against the vendored rust-miniscript.** A scratch test
  (deleted after) called `Descriptor::max_weight_to_satisfy()` from
  `vendor/miniscript` directly: `sh(multi(2,…3))` 1,024, `sh(multi(1,…2))`
  584, `sh(pk)` 436, `sh(pkh)` 532, `sh(sortedmulti(2,…3))` 1,024,
  `sh(wsh(pk))` 249, `sh(wpkh)` 199. So 164 + mw gives 1,188, 748, 600 and
  696 exactly for the bare forms, and 413 and 363 for the nested forms.
  Those two are one under the build's 414 and 364, which is the spec's
  stated 1-WU stack-count convention. By hand on the wire: `sh(multi(2,…3))`
  has rs = 105 (push 2) and L = 147 + 2 + 105 = 254, so varint 3, and
  4 · (40 + 3 + 254) = 1,188. `sh(wsh(pk))` has (41 + 35) · 4 = 304 plus a
  witness of 1 + 73 + 1 + 35 = 110, so 414. `sh(wpkh)` is 256 + 108 = 364.
  `cost.rs` `scriptsig_extra_wu` (L265-277) matches `Plan::scriptsig_size`
  (`vendor/miniscript/src/plan.rs` L239-252: a bare `sh()` is the template's
  `witness_size`, items plus the item-count varint, with no redeemScript;
  ShWsh and ShWpkh are 35 and 23 bytes and leave out the push opcode) and
  `Sh::max_weight_to_satisfy` (`descriptor/sh.rs` L176-207). Operator
  precedence in `4 * (…).saturating_sub(…)` is correct, since the method
  binds first. No under-costing: the only gap is the BIP 144 1-WU empty
  witness, which the spec leaves out explicitly (L15622-15625).
- **TRACE.** Every phase row's columns sum to its Rows. The columns sum to
  the Total of 2,145, and the phase rows sum to 2,145. The 56 log rows by
  (phase, kind) equal the stated deltas. No duplicate row name. Every row's
  test fn exists exactly once. Every quote is on its cited line at both
  `9d820cd` and HEAD (all checked by script).
- **No address, path, key, vector or snapshot file changed.** The diff
  touches no `tests/vectors` or snapshot file, and the vector, corpus and
  snapshot rows pass.
- **CRLF and the manual.** No CR in any changed file or in `45-mr.md`. Every
  long flag of `mr verify --help` appears in `45-mr.md`.
- **Passphrase hygiene.** The prompt reads through `ask_secret`
  (`common.rs` L1705), which turns the echo off and returns
  `Zeroizing<String>`. `parse_passphrases` returns `Zeroizing` and its
  error names the position and says "(not echoed)". `VerifyArgs` has no
  Debug and zeroizes `passphrase` on Drop (`verify.rs` L112-113).
  `Seed`'s Debug omits the passphrase (`seeds.rs` L675-686). Clap errors
  are rebuilt from kind and names, never the value (`main.rs` L320-326).
  No text in `parentage.rs` interpolates a passphrase. The question texts
  are not in the spec: no spec line holds "the hot child's parent's:" or
  "typed a second time:". Reading 10 is a true spec gap. The once-more
  question is `create`'s own text (`hotrun.rs` L420).
- **Prompt placement** (`parentage.rs`). The prompt comes after the
  no-child-entry refusal (L176), the letter-form other-seed refusal
  (L196-203), step (1)'s `--hot-key` paths and one-fingerprint checks
  (L246-247), the position-form other-seed refusal (L254-260) and the
  seed-L-once check (L262-269). It comes before the mismatch (L331) and
  fingerprint checks and before step (3)'s own-card questions. The prompt
  asks exactly twice and `--passphrase` gives one more ask, never a third.
  Two empty answers give the mismatch text, one empty and one not the
  differs text, and EOF at either answer gives the none-given text, all
  exit 1. `--passphrase` without `--hot-record` exits 2 (clap `requires`).
- **The bare `sh()` rule.** `eval::bare_sh_body_plain` (L1734-1743) admits
  `wsh`, `wpkh`, `multi`, `sortedmulti`, `pkh`, `pk_k`, `pk_h`, and `c:` of
  `pk_k` or `pk_h`. It refuses everything else, and any lock changes the
  body tag, so a lock is refused too. `sh(wsh(…))` and `sh(wpkh(…))` are
  admitted. The rule is first in `check_member_tree` (`guard.rs` L396-400),
  so it pre-empts the 520-byte cause. The `create` and `upgrade` template
  refusal (`create.rs` L1620-1629), the row refusal with `upgrade`'s ending
  (`guard.rs` L604-611 and L640-646), §5b's `classic` text (`rows.rs`
  L458-461) and the four error texts (`error.rs` L1952-1996, L2450-2455)
  match §5a and §5b word for word. The skip, recovery, `member`,
  `address`, `export` and the "finds nothing" rule count slot 0, as §5a
  says.
- **PR 52 Q6** (`seating.rs` L4329-4357). The order is: the given seed's
  text, else the fingerprint text when the card carries fingerprints, else
  `--word1`'s text, else the record's. This matches §7 `create`
  L14676-14688. **Q1**: `current.rs` clamps only when E_s > e_hi, and the
  rows pin E_s < e_hi, E_s = e_hi and E_s = e_hi + 1. **Q3** (the slot's
  own refusal is skipped past E_s, never invalid) is pinned by
  `pr52_bare_sh_card_export_skips_every_epoch`. **Q8**: no change, as built.

## Critical

None.

## Important

**I-1. `upgrade` does not refuse an `open`-set lock without `--open-slot`,
which §6 and spec PR 52 Q7 require. The build only counts the flag as
needed.**

- Evidence: `crates/mr-cli/src/create/policy.rs` L164-175 calls
  `guard::deadline_verdict(ev, first, s, tip, ctx.lead, true)` for both
  `create` and `upgrade`, so the `open` exclusion is unconditional. Its own
  comment (L166-168) says "a build reading, §6 says the exclusion takes
  `--open-slot` there". L170-173 only sets `need_open`.
- Spec: §6 L13031-13038 says "Only locks the `open` operation set to their
  minimum are excluded, and only where their opening has been consented
  to: by `--open-slot` at this hand-out, or, for a marked row, by its
  open-consent bit … A marked row without that bit gets no exclusion".
  L13038-13047 replaces that condition **at `create` only** ("**At
  `create`** … this replaces the consent condition above for `create`'s
  own check"). Spec PR 52 item (7) (L5450-5455) answers the build's own
  Minors reading 16 spec gap: "at `upgrade` that includes the deadline
  guardrail's refusal of a lock that `open` set, which the `--open-slot`
  exclusion lifts (§6)". Its Build impact (7) (L5554-5556) tests "an
  `upgrade` whose `--open-slot` only lifts the deadline guardrail". Both
  presuppose that `upgrade` refuses without the flag. §7 `create`
  L14689-14694 says the same ("would refuse without the `--open-slot`
  exclusion").
- Build reading 6 (TRACE L5209-5219) says "Nothing in PR 52 makes
  `upgrade` refuse". But the refusal is §6's, which PR 52 cites and leaves
  unamended (it did not add "and `upgrade`" to "At `create`"). The log
  also drops this from its **Spec gaps** list (TRACE L5269-5272), where
  Minors reading 16 had it.
- Failure scenario 1: an `upgrade` whose `open` row's lock is already past
  passes with no `--open-slot` and no `--accept-deadline`, where §6 says
  the deadline guardrail refuses it.
- Failure scenario 2: with `--open-slot` given, the flag is counted as
  needed and so not warned, yet it changes nothing on an unmarked row.
  That is exactly the "taken in silence" case §7 `create`'s warning rule
  exists to prevent.
- Funds risk is low, since an `open` row is opened on purpose. But this is
  a normative divergence on a guardrail path.
- Fix: either build §6 as written (pass `c.open_slot || marked-with-bit`
  to `deadline_verdict` at `upgrade`, and re-pin
  `m13b_upgrade_flag_preset`,
  `pr30_upgrade_classic_warns_repeats_with_reason` and
  `jf2_25_upgrade_other_card_on_same_keys_still_collides` to give
  `--open-slot`), or take the concrete consequence to the spec thread
  first: every `upgrade --preset classic` with its `open` slot 15 would
  then need `--open-slot`. Until a ruling, restore this item to the log's
  Spec gaps list and correct reading 6's "nothing in PR 52" claim.

## Minor

**M-1. A `--passphrase` for another seed given by position is refused
after step (1)'s `--hot-key` checks, not "before step (1)".**

- Evidence: `crates/mr-cli/src/verify/parentage.rs` L254-260 runs after
  `hr::check_paths` and `one_fingerprint` (L246-247).
- Spec: §7 `verify` L16431-16433 lists "a `--passphrase` for another seed"
  among "the other refusals before step (1)".
- Failure scenario: `--passphrase 2=x` with a `--hot-key` at a wrong path
  is answered with the path refusal first. This is harmless, because no
  prompt comes first and no secret is asked, but it is not the spec's
  order. Reading 11 records it, yet it is not in Spec gaps.
- Fix: read `--seeds` (positions only) before step (1), or list reading 11
  among the spec gaps.

**M-2. PR 52 Build impact (4) is not carried out.** It asks that Q9's
singular "no seating fills it (seat @1 undecided)" be "tried first through
§4's E42 construction … with library-text tests only if that cannot reach
it". Build reading 8 (TRACE L5222-5225) says it "was not attempted". It is
logged as a gap (L5271), but no FOLLOWUPS entry tracks the outstanding
attempt. Fix: attempt it, or add a FOLLOWUP.

**M-3. Behaviour the build readings define has no rows.**

- Missing case 1: a **seated** seed L given by `--passphrase`, which must
  not be asked once more (reading 12/13, `parentage.rs` L311-312, `fills`
  L280-292). Every sitting row uses a no-seat parent, so the `fills`
  branch is never exercised. A `fills` that always returned false would
  pass the suite.
- Missing case 2: two `--passphrase` values for seed L (`PassphraseTwice`,
  L325-327; reading 11).
- Missing case 3: `--passphrase` with `--hot-parent-passphrase no`, which
  should give the mismatch text "(with a passphrase)".
- Fix: add the three rows. For case 1, use a card where seed A fills a
  cold seat.

## Nit

**N-1. TRACE section labels point at §4 status lines.** Rows tagged
"§7 Spending cost L5601", "§5a L5577", "§7 current L5547", "§7 create
L5333" and "§7 L5335" cite the §4 status entries, not the § they name. For
"364 WU, 91 vB", the §7 text is at L15704-15705, split across a line break.

**N-2. `pr51_sitting_wrong_passphrase_refused` (`tests/pr51_build.rs`
L364) quotes the prompt line (L16421), not step (2)'s text.** It also does
not assert that the wrong passphrase "pr51-other" is absent from the
output.

**N-3. `pr51_sitting_passphrase_other_seed_refused_before_prompt` (L378)
checks non-echo with `lacks("=x")`.** A one-letter value proves little.
Use a distinctive value and `lacks` it.

**N-4. `--passphrase 0=…`, or a position past `--seeds`, reads "names seed
0, not seed A" (`parentage.rs` L256-258).** "Not a seed given" would be
truer.

**N-5. "Fills a seat" is defined two ways.** In `verify` it is a key or a
known fingerprint (`parentage.rs` L280-292). In `create` it is given keys
only (`create/hotrun.rs` L411-415). Both are reasonable, but the
difference is not stated beside reading 13.

**N-6. The record text (Minors reading 15) on a no-fingerprint card has no
spec text.** It is still a build reading under PR 52 Q6 and belongs in the
log's Spec gaps. Separately, when both `--word1` and a record confirm the
seat, the `--word1` text wins. That is a fair reading of "`--word1 @j`
alone", but it is unstated.

**N-7. `m11_verify_flag_passphrase` repeats
`pr51_sitting_passphrase_by_letter_passes`.** This is acceptable as the
flag-coverage row, and noted only.

## Build readings, judged

| # | Verdict |
|---|---|
| 1 | Agree (§5a: a member stays derivable for `--next`). |
| 2 | Agree. |
| 3 | Agree. Verified numerically against the vendored source; equivalent to the spec's "in place of `Plan::scriptsig_size`". |
| 4 | Agree. |
| 5 | Agree with §7 `create` L14676-14688; see N-6. |
| 6 | **Disagree** (I-1). |
| 7 | Agree. |
| 8 | Partly: logged, but Build impact (4) asked for the attempt (M-2). |
| 9 | Agree. |
| 10 | Agree. The spec has no question texts; a true gap. |
| 11 | Acceptable, but the position form is not "before step (1)" (M-1). |
| 12 | Agree. |
| 13 | Agree (N-5). |
| 14 | Agree. |
| 15 | Agree. |
| 16 | Agree. |
| 17 | Agree. |
| 18 | Agree. |

The re-pinned rows (`pr48_*`, `pr45_*`, `m13a_`/`m13b_` hot-parent rows,
`jf3_nit_passphrase_flag_in_read_verbs_is_explained`, `jf2_7_*`,
`pr41_placeholder_passphrase_holder`, the flag-coverage counts) follow
PR 51 and PR 52 and lose no coverage. The 520-byte text moved to
`pr52_p2sh_size_on_plain_sh_multi_16_keys`, and `pr48_member_address_p2sh_refusal`
now pins the slot refusal at epoch 2 as well. The manual (`73bdd85`)
mirrors every item, has no CRLF, and covers every `verify` flag.

0 / 1 / 3 / 7

**RED** (I-1 needs a build change or a spec-thread ruling before GREEN).
