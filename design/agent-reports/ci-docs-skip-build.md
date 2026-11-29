
# Re-run after: ci: run decision skips a docs-only PR push (port of refugium-wallet #33)

PR #106. Applies ci-skip-constellation SPEC.md (GREEN at e8f831d), Part B.

## Change

```
 .github/workflows/ci.yml   |  70 ++++++++++-
 ci/code-docs-check.sh      | 165 +++++++++++++++++++++++++
 ci/code-docs-check.test.sh | 128 ++++++++++++++++++++
 ci/code-docs-exempt.txt    |  10 ++
 ci/docs-only-paths.txt     |  12 ++
 ci/run-decision-test.sh    | 292 +++++++++++++++++++++++++++++++++++++++++++++
 ci/run-decision.sh         | 174 +++++++++++++++++++++++++++
 ci/shared-ci.sha256        |   2 +
 8 files changed, 852 insertions(+), 1 deletion(-)
```

## Gate

`gate-mr: 0 failure(s)`

## Local checks

```
ci/code-docs-check.sh: OK
ci/code-docs-check.test.sh: OK
run-decision tests: 51 passed, 0 failed
code-docs-check.test.sh: 41 passed, 0 failed
code-docs check: ok (392 files scanned, 1065 docs files)
```

## L1 (code head 1ccd6593c9b9a228eeabd2e80ccb80b144b57016)

```
run 40045686137    CI                             pull_request   success    ok
  CI/run decision                                  success    ok
  CI/vendor/ satisfies Cargo.lock; git sources grounded success    ok
  CI/cargo doc                                     success    ok
  CI/cargo fmt                                     success    ok
  CI/cargo test (linux)                            success    ok
  CI/regtest (Bitcoin Core 31.1)                   success    ok
  CI/cargo clippy                                  success    ok
  CI/cargo test (windows)                          success    ok
  CI/cargo test (macos)                            skipped    ok (allowed skip)
pr-checks: PASS (mnemonic-refugium 1ccd6593c9b9a228eeabd2e80ccb80b144b57016)
```

## L2 (docs head 4027312aa0db9d3d544a61e961fe540f2a618a43, previous head 1ccd6593c9b9a228eeabd2e80ccb80b144b57016)

- run 40046448399 job 120729160759 `CI/run decision`: `reason=all 1 commit(s) in 1ccd6593c9b9a228eeabd2e80ccb80b144b57016..4027312aa0db9d3d544a61e961fe540f2a618a43 touch only docs (per ci/docs-only-paths.txt), and before's run passed`
- run 40046448399 job 120729221856 `CI/cargo test (macos)`: skipped
- run 40046448399 job 120729221863 `CI/cargo doc`: skipped
- run 40046448399 job 120729221959 `CI/cargo clippy`: skipped
- run 40046448399 job 120729222205 `CI/regtest (Bitcoin Core 31.1)`: skipped
- run 40046448399 job 120729222218 `CI/cargo test (${{ matrix.os }})`: skipped
- run 40046448399 job 120729222375 `CI/cargo fmt`: skipped
