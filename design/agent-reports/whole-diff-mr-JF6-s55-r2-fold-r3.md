C=0 I=0 M=1 N=2

Re-check r3 of the fold of whole-diff-mr-JF6-s55-r2-fold-r2.md I-1. Delta: `git diff 8fcdbefb ef26dca4` (design/FOLLOWUPS.md, design/SPEC_ERRATA_mr_v0_1.md). Read-only; nothing built.

## Critical

None.

## Important

None. Every factual claim in the new text checks out against the code (see Verified).

## Minor

**M-1. "The only trigger is a typo, `1` typed for `l`" is narrower than the code.** design/FOLLOWUPS.md:841, design/SPEC_ERRATA_mr_v0_1.md:11316-11317.
`card_strings` (crates/mr-cli/src/common.rs:284) fires on any whitespace token whose first three characters are `mr1`, case-insensitive. Any typo that leaves a group reading `mr` + `1` triggers it, not only `1` for `l`: a stray `1` inserted after a group starting `mr`, or `1` typed for another symbol (`7`, say) in that position. The conclusion is unaffected: every such string holds a `1` past the prefix, which `codex32::parse` refuses (`InvalidCharacter`, crates/mr-codec/src/codex32.rs:69-76). So no valid card splits and nothing is accepted. Suggested wording: "Only a typo that leaves `1` straight after `mr` at the start of a group (most plausibly `1` for `l`) splits there." This is not marked Important because the false part is the example, not the "not a defect" verdict. Your call if you want it treated as a false claim.

Related, on the same lines: "the only effect is which strings the refusal names" (FOLLOWUPS:841) and "the refusal names other strings" (E56:11317) slightly understate the effect. If the typo'd group is exactly `mrl` → `mr1`, the piece is `mr1` alone. `read_card_any_network` (common.rs:236-240) then gives its "`mr1` alone / a space after mr1" refusal, so the refusal's wording changes as well as the strings it names. It is still a refusal, so this is harmless.

## Nit

**N-1. Status and Tier values fall outside the file's legend.** design/FOLLOWUPS.md:842-843. The legend (FOLLOWUPS.md:16-17) allows `open` | `resolved <COMMIT>` | `wont-fix — …`, plus a fixed tier list. Its precedent for a non-defect is `Status: invalid` with the tier kept (FOLLOWUPS.md:184-185, 204-205). The new `closed: not a defect` and `Tier: none` are clear but new spellings, so a grep for `invalid` will miss this entry.

**N-2. "Nothing is accepted" is true up to checksum chance.** design/SPEC_ERRATA_mr_v0_1.md:11317. A split piece is accepted only if it is itself a valid string, which is negligible (a full codex32 checksum match). The entry as first filed made the same claim, so there is nothing to change; noted only for completeness.

## Verified

Q1, the claims in the new text:
- `ALPHABET = "qpzry9x8gf2tvdw0s3jn54khce6mua7l"` (crates/mr-codec/src/codex32.rs:33) matches the quoted string exactly and has no `1`. Lookup is through `to_ascii_lowercase` (codex32.rs:73), so `1` is absent in either case.
- `card_strings` (common.rs:283-307) splits at `split_whitespace` tokens whose first three characters `eq_ignore_ascii_case("mr1")`. It splits only when at least two such tokens exist (common.rs:287). "At every" is accurate once a split happens.
- `card_value_strings` (common.rs:339-355) wraps `card_strings`. Its callers are crates/mr-cli/src/export.rs:738 (`--card` values, `a.more`) and crates/mr-cli/src/create/sibling.rs:498 (the `read_one` path that serves `--sibling` and `--bundle-card`). There are no other callers. The positional card goes through `card_strings` in `read_card_any_network` (common.rs:235).
- The other triggers asked about:
  - An `mr1` HRP inside the data cannot occur, because there is no `1` in the alphabet.
  - Upper case cannot trigger it either: `MR1` also needs a `1`.
  - `m` and `r` are data symbols, so a group can begin `mr`, but its third character cannot be `1`.
  - Hyphens are not split points: `split_whitespace` ignores them, so a `mr1-…` token is one piece. `strip_separators` (codex32.rs:51-55) drops `-` and whitespace only after the split.
  - A token that is exactly `mr1` (the user spacing the HRP off) is a real string start and is intended.
  - So the "no valid card splits" verdict holds.
- "Already invalid": `parse` takes the prefix as the first three characters (codex32.rs:64-69) and maps every later character through `ALPHABET`. A `1` there is `InvalidCharacter`.
- The cited review exists at design/agent-reports/whole-diff-mr-JF6-s55-r2-fold-r2.md and its I-1 matches the description.

Q2, residual "1 in 32,768" or valid-card-splits claims:
- Repo (`*.md`, `*.rs`, excluding design/agent-reports, vendor/ and target/): the only hit is design/FOLLOWUPS.md:841. That is the new text quoting the retracted figure as wrong, which is correct. All vendor/ hits are unrelated libc/itoa constants. The slug `split-at-a-group` appears only in FOLLOWUPS.md and SPEC_ERRATA (the rewritten N-3). No other text claims a valid card can split.
- Toolkit /scratch/code/shibboleth/tk-worktrees/o0042a/docs: every hit is unrelated. They are `older(32768)` descriptors, "32,768 blocks" (41-mnemonic.md:588), `decay-32768.bsms`, and "2^15 = 32768×" (4a-slip39-split.md:117). No mr1 split claim appears.

Q3, formatting: the diff has no double-backtick span and no backtick-terminated double span. It adds no `<placeholder>`; the `<short-id>`, `<key>`, `<x>` and `<keys>` hits are in unchanged context lines. The list items in both hunks are well formed (FOLLOWUPS bullets keep the `- **Field:**` shape; the E56 N-3 continuation lines are indented 4 spaces under the `  - N-3:` item, matching their neighbours). No tables are touched.
