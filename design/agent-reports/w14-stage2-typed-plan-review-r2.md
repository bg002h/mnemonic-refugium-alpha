**PLAN/GATE r2: PASS within this review's scope — 0 Critical / 0 Important / 0 new Minor / 0 new Nit.** R1 I-1 is closed at the plan/coverage level. One inherited Minor, M-1, remains deferred; it does not hold this gate. No runtime implementation or product acceptance is claimed.

Fixed input: `2b2c2f5c33ea16fb07961f9128808f2e59548bf9`, branch `build/w14-stage2-typed-results`, worktree `/scratch/code/shibboleth/mr-w14s2-typed-results`. Runtime base remains `ac87bc01b2104fdefeadb4f39423acd58b007032`. The worktree was clean on entry. R1 is preserved byte-for-byte in `4e908a81`; the complementary report is preserved in `29acbb59`; the separate correction is `2b2c2f5c`. I did not author the correction. **Fold attribution: 0C / 0I / 0M / 0N introduced by that correction.** The inherited M-1 is unchanged, not a new fold finding.

Re-read the applicable workspace/ancestor guidance, target CLAUDE and coordinator rules. Reviewed the entire 144-line plan, shell gate, inventory checker and its self-tests, the complete CI addition, all ten current TRACE Rule cells, and their relationship to API §3.7 and the normative stub. Rechecked the inherited validation steps and unchanged runtime/toolchain/manual inputs. The complementary review retains ownership of semantic specification/runtime compatibility. Its r1 findings were read to establish the required coverage changes, not to duplicate that review.

**R1 I-1 closure.** Plan lines 66–73 and 100, together with TRACE's `w14s2_typed_failure_kind` row, now require the signet QMS3 refusal with the exact vector `[1, 2]`, exit 1, empty kits, exactly one forwarded failure callback carrying that complete vector, and existing-API result/deferred-stderr/immediate-stderr parity. The accepted override control must have `failure_kind == None`. The singleton QMS `[1]` case remains required.

The mutation requirement now addresses the precise escaped defect: truncate only the typed vector to `[1]`, preserving the variant and CLI/error text. The mutant must compile and fail the complete-vector assertion; the unmutated control must pass. Revision, mutation diff, selected-test count and assertion failure must be retained. A wrong variant, compile error or empty selection cannot substitute for this evidence. These are adequate plan obligations to close I-1; their execution remains owed at implementation GREEN.

**Whole acceptance coverage.** Each row still represents one required Rust function in `api` within `mr-codec::codec_tests`, not one fixture invocation. A bounded comparison confirmed that every current Rule cell retains its entire r1 Rule text; only four rows append obligations. No original acceptance case was removed or weakened.

| Required row | Coverage at this input |
|---|---|
| `w14s2_typed_kitview_refuges` | QMSF, every kit/shape, complete seat and path data; §3.7's types table now also defines the seed qualifier |
| `w14s2_typed_alone_spend` | X, QOH, TS and helper: Alone/With/Never/empty cells, needs lines and person-level aggregation retained |
| `w14s2_typed_creator_verdict` | Holds, exact one-root/two-root Regrow payloads, and admitted Never in every kit retained |
| `w14s2_typed_failure_kind` | Original QMS plus QMS3 complete vector, once-only forwarding, override control, both stderr channels and typed-only truncation discriminator; I-1 closed |
| `w14s2_typed_band` | Exact QOH height/date band and empty unlocked path retained |
| `w14s2_typed_matches_print` | All original 20 requests and enum/field obligations retained, plus the successful qualified same-letter signet request: 21 requests, 17 admitted and 4 refused |
| `w14s2_typed_callback_order` | Admitted order/forwarding/completeness, early refusals and later callback retention retained; explicit missing-key refusal now checks no mint/kit/plate/checklist hooks, empty collections, None kind and API/immediate-stderr parity |
| `w14s2_typed_late_unlock` | Soft/hard boundaries, override limits, actual shape, first-refusal ordering, unrelated earlier errors and output/result parity retained |
| `w14s2_typed_shapes_errors` | Invalid/duplicate name/fixed locations, comments/blanks/CRLF/later block, unrelated errors untyped, empty kits and parity retained |
| `w14s2_typed_stdout_fields` | Exact spaces/numbering/order, secret-note placeholder, per-role plate ownership, child's letter and retained repeats; qualified same-letter seed assertions added |

The new seed-reference case is concretely recoverable from the preserved semantic r1 report: the two public records, first fingerprint changed to `00000000`, seat map `B,B`, and qualified creator/cosigner roles. TRACE requires two distinct qualified seat rows and two reported seed references while preserving the existing outcome, admission, warnings and ms1 letter projection. Plan lines 57–58 explicitly preserve even the printed zero fingerprint. The stub's added optional `seed_fingerprint` field and §3.7 mapping align with those coverage obligations; the original normal Own, Root(Some), Root(None) and Hot cases remain in the matrix. Merely comparing unchanged prose cannot replace the new typed-field assertion.

The no-key control is an additional callback-row case, not a replacement for a successful create or a later-failure case. The spec now limits its screen mapping to a create that reaches the existing callback boundary. The outstanding source of pre-sitting GUI data is explicitly assigned to the stage-2 GUI specification in FOLLOWUPS. The plan neither adds a preview route nor authorizes moving callbacks, bypassing admission or fabricating keys. This is coherent scope/coverage routing; resolution of the later GUI design is not claimed here.

**Gate checks and evidence.** Fresh checks were bounded and read-only; their results are recorded here. No new scratch scripts/logs were written and no cargo build, stub run, runtime suite, Core run, manual lint or remote CI run was performed.

| Check | Result |
|---|---|
| `python3 -B -I scripts/test_w14s2_api_inventory.py` | Exit 0; all 13 tests passed against the revised plan/TRACE inputs |
| `python3 -B -I scripts/w14s2-api-inventory.py` | Exit 0; exactly ten unique matching W14S2API rows, count one each |
| Same checker with `--nextest-json /scratch/code/shibboleth/w14-stage2-typed-evidence/baseline-tests.json` | Expected exit 1: `w14s2_typed_kitview_refuges: expected 1 compiled test, got 0` |
| Actual baseline discovery reconciled with current TRACE | W14S2: 89/89 compiled, selected and nonignored; W14S2API: 0/10, expected before implementation |
| Separate `bash -n` calls on both shell gates | Both exit 0 |
| `git diff 29acbb59..2b2c2f5c --check` | Exit 0 |
| Fold evidence hashes | All 16 SHA-256 entries match: seven current source inputs and nine retained logs |
| Original Rule-cell preservation and report preservation | All ten original Rule cells remain prefixes of their current cells; r1 report equals the preserved commit's bytes |

The baseline JSON retains SHA-256 `faed453c1c08161702d6ba78b57f17b9e78c30eb9a13b55e6a2b057c6bdf9048`. Its expected missing-test rejection remains discovery evidence, not runtime RED. The executable inventory rules still reject missing, duplicated, ignored, unselected and wrong-binary/module tests. The gate/checker/self-tests/CI addition and reused gate are byte-unchanged from r1, so the earlier 100 independent real-schema adversarial probes remain applicable; repeating them or the expensive suite was unnecessary.

Reused evidence: `design/agent-reports/w14-stage2-typed-r1-fold-gate.txt` and its nine logs under `/scratch/code/shibboleth/w14-stage2-typed-evidence/spec-gate-r1-fold/`. The log endings confirm the recorded inventory/self-test success, Rust 1.85.0 stub check/clippy/rustdoc success, TRACE checks and self-tests, code-docs check, and empty successful whitespace output. TRACE checks report zero new misses and zero stale entries; their existing allowlisted misses are not newly proved assertions. Hash verification ties the recorded run to the revised spec, stub, TRACE and plan; it does not turn signature checking into production behavior evidence.

Phase accounting remains ten API rows plus 89 legacy W14S2 rows. New fixture legs do not require changing the function-count constant or CI selector. The Linux CI inventory hook still uses actual nextest JSON after the full run. Windows runtime validation, conditional macOS, Core regtest, toolkit-manual checks and the run-decision policy are unchanged. The local wrapper still runs exact API selection and inherited full-gate steps 1, 2, 4–9 and 13–15; toolchain pinning, required Core/ignored-test execution, default manual-pin ancestry checking and unchanged-output requirements remain intact. As in r1, the inventory establishes registration/selection, not assertion semantics or fixture completeness.

Initial missing-symbol RED remains distinguished from runtime failure. Once implementation exists, all acceptance legs, the four original mutation families and the explicit QMS3 truncation must earn their runtime evidence. Production, signature-stub and mutant targets remain separate. New cases use signet/public data; stdout secret placeholders and the existing stderr boundary remain required. No secret-erasure or live-wallet claim is added by this fold.

**Deferred M-1.** FOLLOWUPS `w14-typed-gate-resume` records the unchanged fixed-log overwrite/repeated-step limitation with status `deferred-minor`, owned by post-stage-2 validation tooling. It correctly avoids a tooling fold in this correction. Durable task checkpoints and the handoff remain required; any reused success must still match its inputs.

No C/I findings remain in the plan/gate scope, and no new fold-induced coverage defect was found. Only this r2 report was written in this turn. No product or tooling files were changed, and no commit or push was made. Preserve this report before any subsequent fold; semantic review and implementation acceptance remain separate gates.
