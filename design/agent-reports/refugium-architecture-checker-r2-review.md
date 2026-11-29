# Independent Refugium checker correction review, round 2

Date: 2026-10-30.

Verdict: **0 Critical / 0 Important / 0 Minor / 0 Nit**.
**Round-one I-1 is closed.** The Refugium correction and its bounded toolkit
counterpart pass independent correction review. No new finding or required fold
was identified. This verdict covers the static checker scope below, not product
behavior or release readiness.

## Reviewed state and scope

| Repository | Branch | Reviewed HEAD |
| --- | --- | --- |
| mnemonic-refugium | docs/refugium-architecture | 9e45cf835efd6e906e065695e672930af1bd6203 |
| mnemonic-toolkit | docs/constellation-architecture | d3451cc3b8537e5db035977a87a700f2fc82ab77 |
| refugium-wallet | docs/refugium-architecture | e279ca012d1355b697928c74cef6fcece6bff0fb |

All three worktrees were clean at entry and at the final state check before this
report was written. The heads remained unchanged during review. Applicable
instructions, the Refugium acceptance plan, coverage statements, and current
fallback routes were read. The prior report remains byte-for-byte identical to
the file persisted at `b3dc8ab1`; that commit precedes the Refugium fix.

Reviewed the complete correction diffs:

- Refugium `cdf7649c93f27b2bb9c6d03670c960b072ae5cdc`: URL parsing correction and
  two added regression tests.
- Toolkit `a97b6176646baee1824e7cade2c11b2a17bcbb8d`: the corresponding parsing
  correction and local/branch/immutable regression coverage.
- Following metadata/link changes through the heads above: documentation
  references and fallback pins. Source/consumer snapshot rows are unchanged.

The Refugium checker received bounded whole-checker acceptance testing. Toolkit
review was limited to the counterpart correction, its interaction with existing
branch/path/object checks, its regression suite, and the current static inventory
check. This was not a repeat of the original toolkit audit. Guide authorship and
architecture accuracy remain separately owned; this review adds no architecture
findings or assertion that an earlier architecture review missed anything.

## I-1 closure and regression assessment

Both implementations now call `urlsplit(target)` before decoding `path` and
`fragment` separately. Neither decoded component is split again. Consequently,
`%23` and `%3F` in a path remain filename data, and `%2523` is decoded once to
literal `%23`, not twice to `#` or to a fragment boundary.

I extracted and executed the original round-one report's Python reproduction
without changing its code. Against the corrected Refugium checker:

| Original reproduction case | Exit | Result |
| --- | --- | --- |
| Ordinary missing local target | 1 | FAIL |
| Local valid `#L1` fragment | 0 | PASS |
| Local missing `%23L1` filename | 1 | FAIL, no PASS |
| Immutable valid `#L1` fragment | 0 | PASS |
| Immutable missing `%23L1` filename | 1 | FAIL, no PASS |

The independent assertions that the literal `guide.md#L1` filesystem and Git
targets were absent still passed. Only the two valid controls printed PASS.
This directly closes the reported false PASS rather than merely relying on new
tests that resemble the implementation.

The fold leaves the remaining validation logic intact. Refugium still rejects
moving/unrecorded revisions and queries, checks allowed reference paths, compares
Git kinds, and validates fragments. Toolkit still distinguishes its configured
documentation branch from immutable revisions; branch links still require
matching literal index entries and reject symlinks, wrong kinds, untracked files
and escapes. Its immutable links still use recorded revisions, path scope and
Git object kinds. The fix does not import toolkit branch-link support into
Refugium.

An additional isolated-fixture matrix exercised 49 assertions beyond the suites:
22 Refugium assertions (6 accepted, 16 rejected) and 27 toolkit assertions
(10 accepted, 17 rejected). These covered:

- Literal `#`, `?` and `%23` filenames, lowercase `%3f`, separately encoded
  heading fragments, missing encoded filenames, and prevention of double decoding.
- Local and immutable links in both checkers, plus tracked branch links in toolkit.
- Wrong file/tree kinds, fragments on directories, missing headings, unrecorded
  revisions and targets outside an immutable documentation reference's scope.
- Refugium query, moving-branch, uppercase-SHA and traversal rejection.
- Toolkit encoded branch filenames rejected while untracked and accepted after
  staging, plus rejection of an encoded symlink target and repository escape.

All assertions produced the expected acceptance or rejection. All writes and
Git mutations for these probes occurred only inside disposable synthetic fixtures,
which were cleaned up.

## Independently executed acceptance checks

Each repository's existing checker suite ran once using:

```sh
python3 -B -m unittest discover -s docs/architecture -p test_check.py
```

Results: **13 Refugium tests passed; 20 toolkit tests passed**. The retained tests
also cover the earlier hash/resolution, cached-default, ancestry, reference-scope,
kind and fragment failures. Toolkit tests retain coverage of configured branch
names, SHA-shaped branch rejection, exact literal index entries, staged targets,
symlinks and documentation allowlists.

From the Refugium worktree, the current acceptance invocation was:

```sh
python3 -B docs/architecture/check.py \
  --extra-markdown design/PLAN_refugium_architecture.md \
  --extra-markdown /scratch/code/shibboleth/architecture-worktrees/mnemonic-toolkit/docs/architecture/WORKSPACE_AGENTS.md
```

Observed:

```text
PASS: {"hashes": 28, "links": 176, "markdown": 9, "references": 5, "repositories": 2}
```

Both Refugium `--snapshot` modes were also executed using each inventory row's
recorded source revision. Each emitted row exactly equaled its inventory row.
No snapshot files were written.

From toolkit, `python3 -B docs/architecture/check.py` produced:

```text
PASS: {"documentation_refs": 6, "gitlinks": 1, "hashes": 35, "links": 299, "markdown": 13, "repositories": 7}
```

Whitespace checks passed for the Refugium changes from `b3dc8ab1` through HEAD
and the toolkit changes from `a97b6176^` through HEAD. The author's reported RED
runs and code/docs guards were not rerun or counted as independent executions
here; the current GREEN suites, original reproduction, additional fixture probes,
snapshot comparisons and link checks above were independently executed.

Reviewed checker SHA-256 values:

| Checker | SHA-256 |
| --- | --- |
| Refugium | 7e0239226cdf0906f119f8f124dab6696e460f0125bc95fabddfa9cfaa54c661 |
| Toolkit | b480f2f0d1b52b491623f68d9b499329e93146725ec4f9e78195b1bff5f627bf |

## Pins, fallback routes and remaining delivery scope

The repository rows were compared directly with their pre-correction versions
and are identical, including selected dependency resolutions. The main mr
baseline remains `a0866aa31d325bb44f01e886d624e9390211d852`; the wallet source
baseline remains `f081c7bea12c9328c118575b8fe0ecdfcf054997`; its consumed mr-codec
revision remains `eddde265af1b68d3d1e3b463c0ce004537af01d1`. Main source and consumer
identities remain distinct. The guide prose is unchanged by this correction.

The current checks include wallet fallback links and the expanded workspace
template. Refugium fallback targets pin `cdf7649c93f27b2bb9c6d03670c960b072ae5cdc`;
the template's constellation fallback pins
`a97b6176646baee1824e7cade2c11b2a17bcbb8d`. Both objects are commits, admitted by the
appropriate documentation-reference records, and reachable through their local
documentation branch refs. Local checks establish object availability and target
validity, not remote publication or indefinite retention. Existing retention and
repinning guidance remains applicable.

The actual `/scratch/code/shibboleth/AGENTS.md` still contains the original
constellation guidance. Installation of the expanded template remains the
parent-owned delivery step; it was neither performed nor represented as complete.

No product/runtime suites, GUI, wallets, nodes, secrets, HTTP checks, real-source
changes, real-repository metadata mutations, commits or pushes were performed.
Concurrent merge, manual-pin, binary-installation and coordinator tasks were left
alone. This review does not require a moving default branch to equal the dated
source snapshot. Full Markdown parsing, runtime/API correctness, architectural
semantics and live remote freshness remain outside the stated checker contract.

This report is the only retained filesystem change and was written as the final
action. No Minor/Nit items were raised; any future such items remain subject to
Refugium's deferred follow-up policy.
