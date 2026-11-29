# Section K: kit notes (AT52, AT72, AT73), the destination rule, §7a's rows

Read `briefs/common.md`, then `briefs/wave2-common.md`; both bind. You
write GREEN step **K** (plan step 9; order M, L, V, O, G, S, H, K, P)
and your rows' RED blocks. Worktree:
`/scratch/code/shibboleth/mr-j3-sec-K`. RED range: R700-R799,
E700-E799. Files: `K-red.md`, `K-green.md`, `K-planowned.md`,
`K-progress.md`, `K-summary.md` in `/scratch/code/shibboleth/mr-j3-parts/`.
Your code: `crates/mr-codec/src/kits.rs`, `handout::destination_rule`
(`crates/mr-codec/src/handout.rs`; section M changed other functions of
that file in wave 1: your FIND blocks stay inside `destination_rule`
and its texts), and the tests below. You do not touch `lost_or_stolen/`.

## Items

- **Build impact (9)**: AT72, AT52 and AT73 appended to the kit notes of
  `create` and `upgrade` (built by the same kit builder), after every
  line today's rules print, in this order, each when its condition
  holds (§5f *Kit notes*; r1 I-10); every golden kit-notes output they
  extend re-pinned by name, each re-pin showing only those lines; the
  guard row `fj3_kit_outputs_gain_only_j3_lines` ("every golden
  kit-notes output at the J3 build's base differs from HEAD's only by
  AT72, AT52 and AT73 lines at its end (literals copied at the base)"):
  design it as J2's guard `fj2_root_outputs_gain_only_j2_lines` was
  (its base capture made at RED by an `#[ignore]`d capture test, step 1
  of the plan runs it once and pins its sha256; read
  `crates/mr-cli/tests/fj2_guard.rs` and the J2 plan's step 1.3), its
  capture files under `crates/mr-cli/tests/fj3_base/`.
- **Build impact (10)**: `handout::destination_rule`'s (b) and (c) lines
  as §5f *The hot-device recipe per shape* gives them; its other lines
  and `address --compromised`'s refusals unchanged; row
  `fj3_destination_rule_lines` (J3-OPEN-R1 Q5 option B: `--seeds` B and
  D, no `--keys`); every existing row pinning the destination rule
  (TRACE *Rows J3 changes*) re-pinned.
- **Build impact (12)'s §7a part**: the five rows whose quotes the
  rewritten §7a strands (each in `scripts/trace-quote-allowlist.txt`):
  `m11_address_compromised_hot_off_row_refused`,
  `m14_regtest_hot_lost_step1_race`, `m14_regtest_hot_lost_step3_new_set`,
  `m14_regtest_hot_lost_step4`, `jf6_create_compromised_not_given_names_sibling`:
  each TRACE row's quote and Rule rewritten to the new §7a (E blocks;
  each drops its allowlist line: an edit block on the allowlist file),
  and its test rewritten where the new text changes what it runs or
  pins. The `m14_regtest_*` rows run only with Bitcoin Core:
  `bash scripts/regtest-spend/run.sh
  /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin`
  (Core v31.1.0) runs them; measure them there.

## Your rows (row table)

`fj3_kit_at52_at73`, `fj3_kit_at72`, `fj3_kit_outputs_gain_only_j3_lines`,
`fj3_destination_rule_lines`, all in `fj3_kits.rs`, homed at K; plus
every existing test you rewrite (list each in "Rows homed here" with
its file).

Add rows where lesson (a), (b) or (c) finds no row, at least: AT52's
<heir> list with two heirs ("tell Bob or Carol") and with none (the
second sentence left out); AT52's "the first such role in `--role`
order" with two creators; AT72's condition both ways (AT53 printed; not
printed) on `upgrade` as on `create`; AT73 in every kit.

## Deferred minors assigned to you

`mr-fold-j3-spec-r2-deferred-minors` M-3 (the §7a recipe's command
leaves out `--network`), M-6 (destination rule (b)'s "take it with `mr
address` on the successor" leaves out `--kits-updated`);
`mr-fold-j3-spec-r3-deferred-minors` its I-4 note (the destination
rule's hot-loss wording on a seed theft: the owner's);
`mr-fold-j3-spec-r4-deferred-minors` M-3, M-4.
