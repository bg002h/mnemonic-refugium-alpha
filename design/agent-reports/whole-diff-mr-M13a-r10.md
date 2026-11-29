# Whole-diff review r10: M13a, r9 fold (residual wording, refusal hint)

Reviewer: independent review (Claude Opus 5.5), 2026-09-30. Branch
`claude/project-thread-o0042a`. Scope: `git diff 5d67739..4ddea81` and toolkit commit `fe1a165`
(`45-mr.md`). Prior review: `whole-diff-mr-M13a-r9.md` (GREEN; r9-m-1, r9-n-1).

## Verdict

**GREEN**: 0 Critical, 0 Important, 0 Minor, 1 Nit.

## Critical

None.

## Important

None.

## Minor

None. r9-m-1 is fixed: the `label_secret` doc comment, E47, the FOLLOWUPS r8 sentence and the manual
carry the identical sentence "words typed with a mistake or cut short below 4 letters (not list
words) ... 12 3-letter words each with one letter wrong or cut to their first 3 letters". It reads
correctly and agrees in all four places (the code doc comment differs only in line wrapping).

## Nit

### r10-n-1: nothing pins the new "(split a longer word with a separator)" hint

The r7 and r8 label rows compare against a prefix constant (`BOUND`) that ends at "12 characters", so they
pass with or without the hint, and no test asserts "split a longer word". The hint echoes nothing: it is a
fixed string in `common.rs` `label_secret` with no interpolation of the name (only the constants
`LABEL_WORDS`, `LABEL_CHARS`, `LABEL_TOKEN`). Optional: one assertion on the hint in
`m13a_fold_r8_label_token_over_twelve_refused`. Not added, to keep this round to a text fold.

Fixed in this round (trivial text mismatch, commit "M13a review r10 fix"): E47 quoted the refusal
reasons for `--role` and the device name as ending "12 characters; a name is a free label ...", which
the code no longer produces. Both quotes now read "12 characters (split a longer word with a separator);
...". The manual quotes the reason with a trailing ellipsis after "12 characters;" and the TRACE rows
quote the prefix only, so neither differs from the code in a way that misleads; left as is.

## Gates

Captures under `/home/claude/scratch-m13a-r10/`.

| Gate | Result |
|---|---|
| Toolkit manual lint (`lint.txt`, node_modules on PATH) | exit 0, "[lint] OK", 6/6 |
| `cargo fmt --check` (`fmt.txt`) | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` (`clippy.txt`) | exit 0 |
| `cargo test --locked -p mr-cli -- label` (`label.txt`) | exit 0; 0 failed; 19 label tests `ok` (grep of `... ok`) |

The fix commit touched a design doc only; no code gate reruns needed.
