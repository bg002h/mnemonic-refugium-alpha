
# Re-run after: ci: reverse paths-ignore row; scripts/pr-merge-check.sh

PR #107. Copies ci-skip-constellation reference/after-b/R (SPEC-after-b.md).

## Change

```
 ci/run-decision-test.sh        |  22 +++++
 scripts/pr-merge-check.sh      | 216 +++++++++++++++++++++++++++++++++++++++++
 scripts/pr-merge-check.test.sh | 173 +++++++++++++++++++++++++++++++++
 3 files changed, 411 insertions(+)
```

## Gate

`make-after-b-reference --check: PASS (12 files)`

## Local checks

```
ci/code-docs-check.sh: OK
ci/code-docs-check.test.sh: OK
run-decision tests: 52 passed, 0 failed
code-docs-check.test.sh: 41 passed, 0 failed
code-docs check: ok (394 files scanned, 1067 docs files)
pr-merge-check tests: 15 passed, 0 failed
```

## L1 (code head 56d2d6035a377e8a50c65445e802dd9a41bc8839)

```
run 40054715065    CI                             pull_request   success    ok
  CI/vendor/ satisfies Cargo.lock; git sources grounded success    ok
  CI/run decision                                  success    ok
  CI/cargo clippy                                  success    ok
  CI/regtest (Bitcoin Core 31.1)                   success    ok
  CI/cargo test (linux)                            success    ok
  CI/cargo doc                                     success    ok
  CI/cargo fmt                                     success    ok
  CI/cargo test (windows)                          success    ok
  CI/cargo test (macos)                            skipped    ok (allowed skip)
pr-checks: PASS (mnemonic-refugium 56d2d6035a377e8a50c65445e802dd9a41bc8839)
```

## L2 (docs head d0bb1cadd4f670df84b4ba49ea7beb1b31388e9f, previous head 56d2d6035a377e8a50c65445e802dd9a41bc8839)

- no live skip test for R (SPEC-after-b.md §7 step 5: T1 and B-* only)

# Re-run after: ci: fold L3 r1

PR #107. Copies ci-skip-constellation reference/after-b/R (SPEC-after-b.md).

## Change

```
 ci/run-decision-test.sh                      |  28 ++++
 design/agent-reports/ci-after-b-build.md     |  48 ++++++
 design/agent-reports/ci-after-b-review-r1.md | 179 ++++++++++++++++++++++
 scripts/pr-merge-check.sh                    | 219 +++++++++++++++++++++++++++
 scripts/pr-merge-check.test.sh               | 178 ++++++++++++++++++++++
 5 files changed, 652 insertions(+)
```

## Gate

`make-after-b-reference --check: PASS (12 files)`

## Local checks

```
ci/code-docs-check.sh: OK
ci/code-docs-check.test.sh: OK
run-decision tests: 52 passed, 0 failed
code-docs-check.test.sh: 41 passed, 0 failed
code-docs check: ok (394 files scanned, 1069 docs files)
pr-merge-check tests: 16 passed, 0 failed
```

## L1 (code head c56effdb6fb8749ad135a996cfe927500a18bb64)

```
run 40204615612    CI                             pull_request   success    ok
  CI/run decision                                  success    ok
  CI/vendor/ satisfies Cargo.lock; git sources grounded success    ok
  CI/cargo test (windows)                          success    ok
  CI/cargo fmt                                     success    ok
  CI/regtest (Bitcoin Core 31.1)                   success    ok
  CI/cargo doc                                     success    ok
  CI/cargo test (linux)                            success    ok
  CI/cargo clippy                                  success    ok
  CI/cargo test (macos)                            skipped    ok (allowed skip)
pr-checks: PASS (mnemonic-refugium c56effdb6fb8749ad135a996cfe927500a18bb64)
```

## L2 (docs head a4a7747bd4a061493cb88aad0403b689cc0177d3, previous head c56effdb6fb8749ad135a996cfe927500a18bb64)

- no live skip test for R (SPEC-after-b.md §7 step 5: T1 and B-* only)

# Re-run after: ci: fold L3 r2

PR #107. Copies ci-skip-constellation reference/after-b/R (SPEC-after-b.md).

## Change

```
 ci/run-decision-test.sh                      |  35 +++++
 design/agent-reports/ci-after-b-build.md     |  98 ++++++++++++
 design/agent-reports/ci-after-b-review-r1.md | 179 ++++++++++++++++++++++
 design/agent-reports/ci-after-b-review-r2.md | 220 +++++++++++++++++++++++++++
 scripts/pr-merge-check.sh                    | 220 +++++++++++++++++++++++++++
 scripts/pr-merge-check.test.sh               | 185 ++++++++++++++++++++++
 6 files changed, 937 insertions(+)
```

## Gate

`make-after-b-reference --check: PASS (12 files)`

## Local checks

```
ci/code-docs-check.sh: OK
ci/code-docs-check.test.sh: OK
run-decision tests: 52 passed, 0 failed
code-docs-check.test.sh: 41 passed, 0 failed
code-docs check: ok (394 files scanned, 1070 docs files)
pr-merge-check tests: 17 passed, 0 failed
```

## L1 (code head 28ffa978c17ca0745d7656afcc9662938c56eea4)

```
run 40206420114    CI                             pull_request   success    ok
  CI/run decision                                  success    ok
  CI/vendor/ satisfies Cargo.lock; git sources grounded success    ok
  CI/cargo fmt                                     success    ok
  CI/cargo clippy                                  success    ok
  CI/regtest (Bitcoin Core 31.1)                   success    ok
  CI/cargo doc                                     success    ok
  CI/cargo test (linux)                            success    ok
  CI/cargo test (windows)                          success    ok
  CI/cargo test (macos)                            skipped    ok (allowed skip)
pr-checks: PASS (mnemonic-refugium 28ffa978c17ca0745d7656afcc9662938c56eea4)
```

## L2 (docs head ec18d249407b169bd9e3cced9ce8c2aeba265e58, previous head 28ffa978c17ca0745d7656afcc9662938c56eea4)

- no live skip test for R (SPEC-after-b.md §7 step 5: T1 and B-* only)

# Re-run after: ci: fold L3 r3

PR #107. Copies ci-skip-constellation reference/after-b/R (SPEC-after-b.md).

## Change

```
 ci/run-decision-test.sh                      |  33 ++++
 design/agent-reports/ci-after-b-build.md     | 149 +++++++++++++++++
 design/agent-reports/ci-after-b-review-r1.md | 179 ++++++++++++++++++++
 design/agent-reports/ci-after-b-review-r2.md | 220 +++++++++++++++++++++++++
 design/agent-reports/ci-after-b-review-r3.md | 227 ++++++++++++++++++++++++++
 scripts/pr-merge-check.sh                    | 235 +++++++++++++++++++++++++++
 scripts/pr-merge-check.test.sh               | 195 ++++++++++++++++++++++
 7 files changed, 1238 insertions(+)
```

## Gate

`make-after-b-reference --check: PASS (12 files)`

## Local checks

```
ci/code-docs-check.sh: OK
ci/code-docs-check.test.sh: OK
run-decision tests: 52 passed, 0 failed
code-docs-check.test.sh: 41 passed, 0 failed
code-docs check: ok (394 files scanned, 1071 docs files)
pr-merge-check tests: 19 passed, 0 failed
```

## L1 (code head c0e3da2d33bb1298077f8821f03eda2bfbb4d5ed)

```
run 40208349928    CI                             pull_request   success    ok
  CI/run decision                                  success    ok
  CI/vendor/ satisfies Cargo.lock; git sources grounded success    ok
  CI/cargo fmt                                     success    ok
  CI/cargo doc                                     success    ok
  CI/regtest (Bitcoin Core 31.1)                   success    ok
  CI/cargo clippy                                  success    ok
  CI/cargo test (windows)                          success    ok
  CI/cargo test (linux)                            success    ok
  CI/cargo test (macos)                            skipped    ok (allowed skip)
pr-checks: PASS (mnemonic-refugium c0e3da2d33bb1298077f8821f03eda2bfbb4d5ed)
```

## L2 (docs head 50f09512bd094375ae65d282bb29f0473e7e9a51, previous head c0e3da2d33bb1298077f8821f03eda2bfbb4d5ed)

- no live skip test for R (SPEC-after-b.md §7 step 5: T1 and B-* only)
