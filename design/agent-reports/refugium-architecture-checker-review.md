# Independent Refugium static checker review

Date: 2026-10-30.

Verdict: **0 Critical / 1 Important**. The existing suite and current inventory
pass, but the checker has a reproduced false PASS for missing link targets.
The Important finding remains open; this report does not approve the checker gate.
No Minor/Nit fixes are requested in this cycle.

Review target: mnemonic-refugium documentation worktree, branch
`docs/refugium-architecture`, HEAD
`a698cce00fa5696bce08fbca6605151cd909e63c`.
The worktree was clean before writing this report. Reviewed checker SHA-256:
`cf44e07883b8703312a8d34b39b1688fc08ee0ee60e4e943b6602a839e3539d2`.

Scope was limited to `docs/architecture/check.py`, `test_check.py`,
`inventory.json`, their coverage claims in SOURCE_MAP.md/WORKFLOW.md, and the
wallet/workspace immutable fallback routes. Acceptance was read from
`design/PLAN_refugium_architecture.md`, together with applicable root and ancestor
guidance. This is an independent review of the author's artifacts. Architecture
accuracy and guide authorship remain with their assigned owners.

## Important I-1: URL decoding changes the target before validation

Location: `docs/architecture/check.py:138`, with effects in the remote target
checks at lines 142–156 and local target checks at lines 158–162.

`urlsplit(unquote(target))` decodes reserved delimiters before identifying URL
components. Thus an encoded `#` in a filename becomes a fragment delimiter:

- `../guide.md%23L1` names the local file `guide.md#L1`.
- `https://github.com/bg002h/mnemonic-refugium/blob/<recorded-sha>/docs/guide.md%23L1`
  names the Git path `docs/guide.md#L1` at that commit.

Neither target exists in the reproduction. Nevertheless, the checker validates
the different, existing file `guide.md`, checks its first line, counts the link,
prints PASS and exits zero. Both cases use the checker's recognized inline-link
syntax. The remote case has a recorded full lowercase commit SHA and the required
GitHub blob route. This does not depend on branch URLs, HTTP, Markdown titles,
reference-style links, or a full Markdown parser.

Impact: a broken source or fallback link can satisfy the advertised target and
fragment checks. SOURCE_MAP.md:130–134 and the coverage output at check.py:203
therefore overstate what a successful run established for these accepted inputs.
The defect is a validation false PASS, not a runtime wallet defect. None of the
current literal fallback links was found to contain this encoding problem.

### Concrete reproduction

Run from the reviewed mnemonic-refugium worktree. This exact script was executed.
It imports the existing synthetic fixture builder, creates disposable repositories,
and invokes the actual checker CLI with an isolated inventory and Markdown files.
It does not modify the real repositories, their source baselines, or their refs.

```sh
python3 -B - <<'PY'
import importlib.util
import json
from pathlib import Path
import subprocess
import sys

check_path = Path('docs/architecture/check.py').resolve()
spec = importlib.util.spec_from_file_location('fixture', check_path.with_name('test_check.py'))
fixture = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fixture)
test = fixture.SnapshotTests()
test.setUp()
try:
    arch = test.repo / 'docs/architecture'
    arch.mkdir()
    for name in fixture.check.DOCS:
        (arch / name).write_text('# Fixture\n')
    for repo in test.repos.values():
        (repo / 'AGENTS.md').write_text('CLAUDE.md WORKFLOW.md\n')
    inventory = test.workspace / 'inventory.json'
    inventory.write_text(json.dumps(test.inventory))
    cases = {
        'missing control': '../missing.md',
        'local valid fragment': '../guide.md#L1',
        'local encoded filename': '../guide.md%23L1',
        'remote valid fragment': test.url() + '#L1',
        'remote encoded filename': test.url() + '%23L1',
    }
    for name, target in cases.items():
        (arch / 'README.md').write_text(f'[guide]({target})\n')
        result = subprocess.run(
            [sys.executable, '-B', str(check_path),
             '--workspace', str(test.workspace), '--inventory', str(inventory)],
            capture_output=True, text=True)
        print(name, 'exit=' + str(result.returncode))
        print((result.stdout or result.stderr).splitlines()[0])
    assert not (test.repo / 'docs/guide.md#L1').exists()
    missing = subprocess.run(
        ['git', '-C', str(test.repo), 'cat-file', '-e',
         test.rev + ':docs/guide.md#L1'], capture_output=True)
    assert missing.returncode != 0
    print('Both literal guide.md#L1 targets are absent.')
finally:
    test.doCleanups()
PY
```

Observed results:

| Case | Exit status | Result |
| --- | --- | --- |
| Missing control | 1 | Correctly reports missing local target |
| Local valid fragment | 0 | Correct PASS |
| Local encoded filename | 0 | False PASS: the named file is absent |
| Remote valid fragment | 0 | Correct PASS |
| Remote encoded filename | 0 | False PASS: the named Git path is absent |

Each successful invocation printed:

```text
PASS: {"hashes": 8, "links": 1, "markdown": 7, "references": 0, "repositories": 2}
```

The final independent existence assertions passed: neither the filesystem nor
the pinned Git tree contained `docs/guide.md#L1`.

### Required fix and regression coverage

Split the original target with `urlsplit(target)` first. Decode the path and
fragment separately, then validate and use those components without splitting
the decoded path again. Preserve the existing scheme/authority restrictions,
query rejection, immutable-revision checks, path scopes, target kinds and fragment
checks. An encoded delimiter in the path must remain filename data.

Add local and immutable-GitHub negative tests for `%23` in a missing filename,
with ordinary `#L1` positive controls. Include an end-to-end CLI regression so
both nonzero exit status and absence of PASS are verified. If encoded filename
support is retained, add positive fixtures containing a literal `#` in the filename
to establish that decoding selects the intended object. The fix does not require
HTTP, branch-link support, a broader Markdown parser or changes to the inventory
baselines. Re-review the fold after those checks pass.

## Validation performed and evidence limits

The existing suite ran once:

```text
python3 -B -m unittest discover -s docs/architecture -p test_check.py
Ran 11 tests
OK
```

The default checker invocation passed with 2 repositories, 28 hashes,
4 references, 7 Markdown files and 171 links. Adding the toolkit template with
`--extra-markdown /scratch/code/shibboleth/architecture-worktrees/mnemonic-toolkit/docs/architecture/WORKSPACE_AGENTS.md`
passed with 8 Markdown files and 176 links. Thus the supplied 176-link count is
reproducible when that extra file is explicitly included; the default invocation
does not scan it. `git diff --check` was clean before report creation.

In addition to the existing tests, isolated mutations were rejected for an extra
hash entry, a wrong digest, an altered resolution source, an omitted resolution,
incorrect package features, incorrect patches, an uppercase source revision,
unknown reference repository/SHA, missing reference path, empty scope, duplicate
reference, absent cached default ref and absent cached origin/HEAD. A distinct
reference commit with unchanged source baseline was accepted. Links outside its
`docs` scope, a sibling-prefix path, and `docs/../Cargo.toml` were rejected.
The existing tests also exercise unrelated source ancestry, omitted hashes,
manifest/lock/toolchain drift, wrong blob/tree kinds, missing fragments and
out-of-range lines. These observations support those bounded checks; they are
not a claim of exhaustive input coverage.

The main mr baseline remains
`a0866aa31d325bb44f01e886d624e9390211d852`; the wallet's consumed mr-codec revision
remains `eddde265af1b68d3d1e3b463c0ce004537af01d1`. The wallet source baseline remains
`f081c7bea12c9328c118575b8fe0ecdfcf054997`. Inventory comparison verifies the selected
resolution records against each baseline's own Cargo.lock. No baseline or
consumer pin was changed. Optional-title and fenced-heading probes were also
explored as boundaries of the deliberately limited Markdown handling; this review
does not request full Markdown support or use those probes as additional blocking
findings. I-1 is independent of those parser limitations.

## Immutable fallback and delivery observations

All 11 recognized links in the wallet AGENTS.md and all 5 in the toolkit
WORKSPACE_AGENTS.md template passed local object/target validation. This includes
the wallet's two and the template's three Refugium fallback links at
`da096f765183c8d52f292f97453db7586bb4b5ff`. That object is a commit, its documentation
paths are explicitly allowlisted, and it is reachable through the local
`refs/heads/docs/refugium-architecture` ref. This establishes local availability,
not remote publication or permanent object retention. WORKFLOW.md:107–112
appropriately requires retention or repinning at integration.

At inspection, `/scratch/code/shibboleth/AGENTS.md` still contained the original
constellation-only guidance and two constellation fallback links; it did not yet
contain the expanded Refugium template. Both existing links validated. Installing
the expanded root template is the parent's later delivery step in plan item 7;
this report does not claim that step has occurred or perform it. The root should
be checked again as part of that delivery.

No product edits, real-source mutations, real-repository ref/config changes,
runtime suites, GUI launches, wallet/node operations, secrets, HTTP checks,
commits or pushes were performed. All synthetic fixtures were cleaned up.
This report is the reviewer's only retained filesystem change and was written
as the final action. Minor/Nit work, if subsequently identified, remains subject
to Refugium's deferred follow-up policy; I-1 requires resolution before a green
checker-review verdict.
