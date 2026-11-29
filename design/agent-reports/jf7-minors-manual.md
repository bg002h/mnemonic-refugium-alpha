# JF7 Minors: manual update (toolkit commit cb197ef4)

Toolkit worktree /scratch/code/shibboleth/tk-worktrees/o0042a, branch jf7. Commit cb197ef4 (one file: docs/manual/src/40-cli-reference/45-mr.md; .cspell.json unchanged). Not pushed.

## Changes (line numbers in 45-mr.md after the commit)

- L34 Network row, R7-15: export keeps the other-network sentence in the seat's stdout/heir-file line. L3010 (export section) says the same.
- L39 new Conventions row, R7-11: printed placeholders, the refusal texts, exit 2 for numbers and exit 1 for card, seeds and keys. L48 exit-code table: placeholder in a numeric flag, and `--index` above 2,147,483,647 (exit 2), R7-22.
- L65 `--keys` row, R7-6 (a word after a complete plate is its own value) and R7-10 (PlateCharacter text, verbatim from error.rs).
- L66 record row, R7-9: the origin-path-in-fingerprint-place refusal and the `[00000000/PATH]XPUB` form.
- L200 missing-seat bullet: R7-14 lead "no seed and no plate of seat @0 given" with the plate note. Same line range: R7-20 hot-seat text (parent seed only without a passphrase, re-derive hint).
- L258 and L2384-2405: R7-17 typed-numbering hint now "`mr units` labels each key in both numberings, stored and typed"; L2398 R7-18 plates lead (rebind), with the non-plate lead restricted to "one is not an mk1 plate".
- L272 R7-13 off-path binding bullet; L273 R7-12 off-seat record bullet (mint line only at a seat path; the three notes).
- L381 R7-16 refusal names each device record's export path on a no-fingerprints card; L2255 R7-16 co-signer/heir kit note.
- L406 and L469, untied fallback R7-9: the `[00000000/PATH]XPUB` clause was added at both quoted fallback texts (verify's passed line and the ties-exit-1 line).
- L1281 R7-17 `mr units` labels both numberings (example line from the binary); L1430 `upgrade` stored-number sentence no longer says "prints both".
- L1139 (address) and L2514 (upgrade) `--index` rows, R7-22: 0 … 2,147,483,647, exit 2.
- L1577 R7-18 re-mint note typed-numbering clause (REMINT_TYPED_KEYS, verbatim).
- L648 R7-19 verify parentage warning; L2034 R7-19 create --hot-record warning.
- L2162 R7-21 bag step: from-md1 only for seats the (0, 0) md1 keys, full mk encode command.
- L2269 R7-7 (unlabelled line) and R7-8 (cut line takes the card's fingerprint, or the "this line has no fingerprint" refusal; create on a no-fingerprints card reads 00000000).

## Checks

- Stale texts: grep for the old "shows each seat's place", "shows each typed @j's place", "any seat's from", "mk encode --from-md1" and "or its parent seed, with" finds none left in the manual.
- Confirmed against the binary: mr units output (both numberings), the --index refusal (exit 2), the placeholder refusals for the card (exit 1) and for --height and --index (exit 2). The other texts are quoted from the source of c22fd4bd and the tests in jf7_items.rs.
- make lint (MR_BIN set to the refugium debug mr): markdownlint 0 errors, cspell 0 issues in 42 files, lychee 0 errors, glossary-coverage and index checks clean, no .cspell.json change. Step 4 flag-coverage FAILs only for the md, mk, ms and mnemonic binaries (the default cargo-run binaries are not usable here: 226 FAIL lines, none for mr), so make lint exits 2. That is environmental, not from this edit.

## Could not match

- Card-name wording in the R7-19 verify warning: written as "set <id>'s seat @<j>" (the source prints the sibling's name, which I did not run).
- R7-14's "plate k -> seat @j" lines before a refusal in verify: FIXLIST asked for them, E57 does not list them as built; not documented.
- The R7-12, R7-13, R7-14, R7-16 (refusal), R7-19 and R7-20 texts were not run (each needs a built card and keys); they are verbatim from the source.
