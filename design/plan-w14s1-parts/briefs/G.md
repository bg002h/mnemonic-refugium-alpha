# Section G: the fold J guards, their re-captured bases

Read `common.md` (same folder) first; <X> = G.

1. **Re-capture the four bases** exactly as spec §11.1 *Vectors and tests
   that change* says (scratch clones outside `/tmp`, e.g. under
   `/scratch/cache/w14s1-sec-g-clones/`, `git clone --shared --no-checkout
   /scratch/code/shibboleth/mnemonic-refugium <dir>`, checkout the commit,
   `python3 -I <your worktree>/design/w14-tools/stage1probe.py a`, the
   capture test with its variable and `--run-ignored all`, with a
   `CARGO_TARGET_DIR` off `/tmp`; copy each file it writes to the same
   path in your worktree), then from your worktree root `python3 -I
   design/w14-tools/stage1rebase.py`, which must print "stage1rebase: 4
   bases match; fj1_guard.rs: 18 values walk 2b's". Record every command
   and its output line in your report: the plan's RED step repeats them.
2. **Rewrite the guards** so each passes on the final code:
   `fj1_guard::fj1_first_card_bytes_unchanged`,
   `fj1_guard::fj1_first_card_outputs_gain_only_j1_lines`,
   `fj2_guard::fj2_root_outputs_gain_only_j2_lines`,
   `fj3_kits::fj3_kit_outputs_gain_only_j3_lines`. Each guard keeps its
   claim (the live run equals the base but for the lines its fold adds)
   and gains W-14 stage 1's text changes the way J2 and J3 added theirs
   (see `J3_CARD_SEAT_LINES`, `LATER_CARD_LINES`, `new_later_card_lines`
   in `fj1_guard.rs`): an exact base-line to head-line map (or an exact
   inserted line, such as G31's "root values given: …" on every later-card
   run), each built from the spec's stage-1 texts (§7 `create` T8 and the
   root rehearsal line; §5e the later-card line, G31, AT26b, AT28 and the
   successor's rehearsal line; §5f where a kit holds it). Never drop or
   skip a line by a pattern; every mapped line must be found exactly once
   (assert it). The stage-1 texts are in spec §11.1's item list.
3. The guard rows' mutations (rule 6): one that a walk-2b value change
   breaks and one that a stage-1 text change breaks.

Your files: `crates/mr-cli/tests/fj1_guard.rs`, `fj2_guard.rs`,
`fj3_kits.rs`, `fj1_base/`, `fj2_base/`, `fj3_base/`. No new rows unless
rule 7 finds one.
