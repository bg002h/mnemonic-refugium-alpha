r1-moves: 0C/5I/6M/1N

# mr-codec API spec, review r1, slice `moves` (§6, §9, Appendix P, moves.tsv, api-moves.py, api-move-check.py)

Reviewer: independent adversarial review (Opus, medium), 2026-10-18. Spec head
`f912ead3`, base `f8f8b786`. All findings [pre-existing] (r0 author: Opus medium;
the only fold, `f912ead3`, is the rulings header and touches none of them).

Method: read the whole spec; then a **simulated C1**. In a throwaway `git clone
--shared` of the repo at `f8f8b786` (since deleted), I moved every `app/` row of
`moves.tsv` by line range into `crates/mr-codec/src/app/<file>`, used `git mv` for
the whole files, deleted `create/` and `verify/` and left remnants. It applies no
R-PATH/R-VIS edits and does not compile; it is the shape C1 has. On that commit I
ran `api-move-check.py`, then mutated it. I also ran `git log --follow` and `git
blame -C -C` on every `app/` file, spot-checked Appendix P against `git log -L`,
and checked the move closure against the base source.

## What holds (checked, not re-graded)

- History. On the simulated C1, `git log --follow` on each whole-moved file
  (`keys.rs`, `vocab.rs`, `create/*.rs`, `verify/parentage.rs`) reaches every
  base commit (+1 for C1). `git blame -C -C` on the split files (`create.rs`,
  `export.rs`, `common.rs`, `verify.rs`, `seat.rs`, `address.rs`, `handout.rs`,
  `root.rs`, `exit_codes.rs`) blames only 1 to 3 lines to C1 per file; every
  other line goes to a pre-move commit.
- Closure. A word scan of every moved item at the base finds staying items
  named only where B1 to B5 remove the name: the twins, `ask*`, `crate::out`,
  the heir-file calls at L773 and L1984-L1990. The rest are local
  names, such as `create/shapes.rs`'s closure `number` and `owner` inside strings.
  No moved item or moved file's `use` line names `clap`, `libc` or `windows_sys`.
  `common.rs`'s function-local `use clap::…` lines are all inside staying items.
  No `super::` resolves to the crate root, and there are no macros. The only
  `cfg(test)` lines are B5's four plus the three moving `mod tests` and
  `remedy_tests`. Every staying `impl` has a staying self type. The six moving
  impls of staying twins are exactly B1's renames.
- mr-codec's existing modules `export`, `handout` and `root` collide with
  nothing moved code reaches by `crate::`. The three `use` lines that name them
  (`create.rs:40`, `address.rs:12`, `create/rootrun.rs:31`) name items those
  library modules lack, so a missed R-PATH fails to compile. It does not
  silently retarget.
- Counts. 501 move and 102 stay. Per-file counts match §2.1 and §6.2, and the
  export heir block is 30 items.
- Appendix P `commits` column. `git log -L` gives the table's lists exactly for
  `role_why` (633-704), `role_table` (1038-1150) and `slots_of` (838-853).
  `create.rs` has 145 `--follow` commits, first `3f8d8421`, last `d1eda94e`, as
  P.1 says.

## Important

### I-1 `api-move-check.py` fails on the prescribed C1: every whole-file deletion reads as "added, not removed"

Location: `scripts/api-move-check.py`, `hunks()`. §5.5 tells the implementer to
run `python3 scripts/api-move-check.py HEAD`.

Failure: for a deleted file, `git show` prints `--- a/<path>` and then
`+++ /dev/null`. The `+++` branch sets `f = "/dev/null"` unconditionally. Every
removed line of that file is then filed under `/dev/null`, which `inside()`
skips. C1 deletes `create/*.rs` and `verify/parentage.rs` (§5.5: "the
`create/` and `verify/` folders go"). Each of their lines therefore shows as
"added, not removed".

- Simulated C1: **`api-move-check: FAIL (6167 problems)`**.
- A minimal repo with one `git mv crates/mr-cli/src/create/shapes.rs
  crates/mr-codec/src/app/create/shapes.rs` and no other change: `FAIL (3
  problems)`, exit 1.
- With only that line fixed, the simulated C1 gives `FAIL (2 problems)`. Both
  are artefacts of my simulation (two `// ----` separator lines it dropped).

The self-test never deletes a file, so it passes. A printed command fails as
printed on the correct move. The implementer STOPs, or "fixes" the gate.

Fix text, in `hunks()`:

```python
        if line.startswith("+++ ") or line.startswith("--- "):
            p = line[4:]
            if p != "/dev/null":
                f = p[2:] if p[:2] in ("a/", "b/") else p
            continue
```

Add a self-test case: `git mv` of `crates/mr-cli/src/create/shapes.rs` to
`app/create/shapes.rs` with no remnant must pass.

### I-2 `api-move-check.py` cannot fail on reordered or relocated lines, on changed or deleted `//!` lines, or on lines removed from `lib.rs`

Location: `api-move-check.py` (multiset comparison; `admitted()` admits any
`//!` line; `check()` skips every removed `lib.rs` line). Spec §6.3: "Only
these", and "a commit that ... changed line ... fails".

Failure, probed with the I-1 fix applied, so only these holes are measured:

- On the simulated C1, I swapped `app/create.rs` L1702
  (`r.line(format!("md1 card, in the stored numbering: …"))`) with L1710
  (`r.line(format!("template, in the stored numbering: …"))`). They sit in the
  `upgrade` and plain-template branches, so this is a printed-text change on
  both paths, and it still compiles. The check still reports only the 2
  simulation artefacts: **the swap passes**.
- The simulated C1 also dropped every `//!` module doc of `keys.rs`,
  `vocab.rs` and `create/*.rs`. Those docs carry spec § and errata refs (Brian:
  "rule refs kept"). Nothing was flagged.
- `if f == LIB or admitted(t): continue` on the removed side means deleting any
  line of `lib.rs` (e.g. `pub use network::Network;`) is never reported, against
  rule 3.

The gate's backstops (tests and golden) cover only what the suite exercises.
The check is the one tool that claims purity, and it cannot see order.

Related undecided point: §2.1 says a whole-moved file's remnant has "a `//!`
line and the re-export only". R-MOD says "A remnant's existing `//!` lines
stay". Nothing says whether a split file's `app/<file>` gets a copy of its
`//!` docs.

Fix text:

- In §6.3, add: "Order: for each origin file, the moved lines keep their order.
  `scripts/api-move-check.py` compares, item by item (the `api-items` listing
  of the parent and of C1), the normalised text of each item that leaves
  `crates/mr-cli/src/<f>` with the item of the same kind and name in
  `crates/mr-codec/src/app/<f>`, line for line. The items of `app/<f>` appear in
  their parent order."
- In §6.3, add: "`//!` lines: a whole-moved file's `//!` lines go with it
  (`git mv`) and are compared like any moved line. Its remnant holds only R-MOD's
  one header line. A split file's `//!` lines stay in its remnant unchanged, and
  `app/<file>` gets none. The only `//!` line C1 adds is R-MOD's header text,
  exactly."
- In the script: admit a `//!` line only when it is that exact header text in a
  remnant, and report any non-blank line removed from `lib.rs`.
- In the self-test: add three cases that must FAIL: two moved lines swapped; a
  `//!` line of a moved file edited; a `lib.rs` line deleted.

### I-3 Appendix P's `reports` column misses every review that names its commits only by range

Location: `scripts/api-provenance.py`, `reports()`, which matches a hash prefix
or a filename in the commit message. The output is Appendix P.2 and
`provenance.tsv`. The one question asks that the review history of every
moved line stays reachable.

Failure: whole-diff reviews name their scope as a range
(`git diff 2f793a1..30767ad`, "`5c67171` … `be67df7`"), not as each commit.

- 109 of the 501 moved items show `0:` reports. Their rows hold 29 distinct
  commits.
- **19 of those 29 lie inside an `A..B` range that a report in
  `design/agent-reports/` states**. I checked with `git merge-base
  --is-ancestor`. Examples: `3f8d8421` "M13a S1 GREEN: mr create core" is in
  `whole-diff-mr-M13a.md`'s `2f793a1..30767ad`. `98654ed8` and `19d9260a` are
  in `whole-diff-mr-M11.md`. `b9bf6e8b` is in `whole-diff-mr-pr45-r1/r2.md`.
- So `create.rs`'s `TEMPLATE_PRESETS`, `Numbering` and `Deferred` rows tell the
  build reviewers, who get Appendix P as their provenance (§6.4), that no
  review touched that code. Nonzero rows under-list the same way.

Fix text:

- In `api-provenance.py`, also give commit `c` every report whose text names a
  range `A..B` or `A...B` (7 to 40 hex each) with `A` an ancestor of `c` and `c`
  an ancestor of `B`. Include reports in subfolders of `design/agent-reports/`.
- Regenerate with `--write`.
- In §9, after "or that a commit's message names", add: ", or that names a
  commit range containing it (`A..B`, `A` an ancestor of the commit, the commit
  of `B`)".

### I-4 The normative `moves.tsv` tells five staying clap structs they "become" impls, and cites the wrong B steps

Location: `design/mr-codec-api/moves.tsv`, generated by `api-moves.py`. `RENAMED`
is keyed on `(file, name)`, not on kind. The rows are:

```
seat.rs	struct	SeedArgs	20	42	stay	becomes `impl SeedView<'_>` (B1-4)
seat.rs	struct	KeyArgs	74	88	stay	becomes `impl KeyRequest` (B1-4)
seat.rs	struct	SeatCheckArgs	90	101	stay	becomes `impl SeatCheckRequest` (B1-4)
handout.rs	struct	TipArgs	12	26	stay	becomes `impl TipRequest` (B1-4)
handout.rs	struct	GuardArgs	76	105	stay	becomes `impl GuardRequest` (B1-4)
```

These are twins that §4.1 says stay "with their attributes and doc comments
untouched". The table §2.1 calls normative contradicts that on the main path,
and every implementer reads it. Separately:

- "(B1-4)" should be B1 step 3; §5.4 B1 step 4 is `member.rs`/`upgrade.rs`.
- The `root.rs` note "B2-3 gives it `io: &mut dyn Io` first" should be B2
  step 4; step 3 is the call sites.

Fix text, in `api-moves.py`:

- Key `RENAMED` on `(file, "impl", name)`.
- Look it up with `(r["file"], r["kind"], r["name"])`.
- Change `"(B1-4)"` to `"(B1 step 3)"` and `"B2-3 gives it"` to `"B2 step 4
  gives it"`. In the docstring, `rule B1-4` becomes `B1 step 3` and `rule B2-3`
  becomes `B2 step 4`.
- Regenerate `moves.tsv` (`--write`). Re-run `api-provenance.py --write` if
  any key changes.

### I-5 P0 step 2's `api-moves.py --check` fails as printed in a fresh build worktree

Location: §5.1 step 2 and `scripts/api-moves.py` (`ITEMS =
scripts/api-items/target/debug/refugium-api-items`).

Failure: the binary is gitignored. `git ls-files scripts/api-items` lists only
`Cargo.toml`, `Cargo.lock` and `src/main.rs`. In the new worktree
`/scratch/code/shibboleth/mr-build-codec-api` the binary does not exist, and
`subprocess.run([ITEMS, …])` raises `FileNotFoundError` on the first file. No
step says to build it. Its header says `cargo build --offline` in that folder,
which needs `syn =2.0.119` in the local registry cache. With `CARGO_TARGET_DIR`
set elsewhere (as reviewers are told to do) the binary lands outside `ITEMS`
even after a build. A printed command fails as printed.

Fix text, at the start of §5.1 step 2: "`cargo build --offline --locked
--manifest-path scripts/api-items/Cargo.toml --target-dir
scripts/api-items/target` (needs `syn` 2.0.119 in the local cargo registry; a
missing crate is a STOP), then". In `api-moves.py`, when `ITEMS` is missing,
print that command and exit 2 instead of a traceback.

## Minor

- M1 R-PATH ("in moved text") and R-DOC can both apply to a moved doc link
  `` [`crate::common::X`] ``: rewrite the path or unlink it? The checker accepts
  both. Doc-only and fails closed. Conditions: a `crate::` path inside an
  intra-doc link, plus an implementer who picks the other rule.
- M2 The normaliser strips any leading `pub`/`pub(crate)`/`pub(super)` both ways,
  so R-VIS's "exactly the items the compiler reports private" is never checked:
  gratuitous widening or narrowing passes. The compiler and clippy catch
  narrowing. Widening only grows `#[doc(hidden)]` `app`.
- M3 `create.rs` L5287 (`remint_inputs`): `release: env!("CARGO_PKG_VERSION")`
  becomes mr-codec's version after the move. It is byte-identical today only
  because both crates use `version.workspace = true`. §1.3 or §6 should note it,
  so a later split of versions is seen as a printed-text change.
- M4 `api-move-check.py --self-test` makes its temp dir under `<repo>/target`
  and raises `FileNotFoundError` when `target/` is absent (fresh worktree, or
  `CARGO_TARGET_DIR` elsewhere).
- M5 P.1 lists `git log --follow` counts for `exit_codes.rs` (4), `handout.rs`
  (8) and `root.rs` (3). After the simulated C1, `--follow` on their `app/`
  files reaches only C1, since too little of each file moves. §6.4 claims
  `--follow` only for whole files, but P.1 should say that `blame -C -C` (which
  works, checked) is the route for split files.
- M6 `api-provenance.py` cuts every 7-to-40-hex token to 7 characters, so
  decimal numbers such as `1260000` count as commit mentions. It lists only the
  top level of `design/agent-reports/`, skipping `journeys-r7/` and other
  subfolders.

## Nit

- N1 Lines R-PATH rewrites (74 `crate::common`, 10 `crate::exit_codes` and
  others, plus `use` lines) will blame to C1. §6.4's "a sample of lines, which
  must name pre-move commits" should exclude R-PATH/R-VIS/R-DOC lines.

## Design concern (ungraded)

- C1 is "pure" only up to R-PATH, R-VIS, R-DOC and R-LINT, which are mechanical
  edits inside the move commit. Brian's ruling says "moves as a pure-move commit
  separate from changes". It may be worth one line in §6.3 saying these four
  rules are what that ruling allows.
