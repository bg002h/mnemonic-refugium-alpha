# Open questions and documentation drift

Questions still open for Refugium, each checked against the default branches when this
file was last edited. They are handoffs, not requirements. Delete an item when it is
resolved; link the change that resolved it in the commit, not here.

| Item and owner | What is unresolved | Consequence |
| --- | --- | --- |
| Planned `sitting` feature: Sitting and build owner | The [wallet manifest](https://github.com/bg002h/refugium-wallet/blob/main/Cargo.toml) refers to a `sitting` feature of `mr-codec` that the [library](../../crates/mr-codec/Cargo.toml) does not declare. `default-features = false` does not establish a graph free of secret-handling code | Reconcile the feature design, the real dependency graph and its tests when that lane starts |
| API and CLI printed-text parity: API owner | The CLI sets process-wide statics while parsing (for example whether reruns name the tip) and a direct API call does not, so rerun advice such as a coin-mismatch address remedy may differ. Not reproduced at runtime | Add a focused CLI and API comparison before claiming byte parity |
| Device and offline integration: hardware and Sitting owners | Neither repository depends on `mnemonic-engrave`, although [its manifest](https://github.com/bg002h/mnemonic-engrave/tree/master/crates/me-cli) says a Refugium app links the library. Plans that propose device integration are not a runtime edge | Agree source revisions, host contracts and ownership before building the device path |
| Historical status text: documentation owners | The [API specification](../../design/SPEC_mr_codec_api.md) still opens as a draft against an old base, and early plans keep draft status although the work landed | Reconcile status headers when each lane closes; keep the normative decisions and review history |
| CI trigger comment: `mr` CI | The TRACE workflow's [header comment](../../.github/workflows/trace.yml) says general CI ignores all of `design/` and Markdown; [ci.yml](../../.github/workflows/ci.yml) ignores only agent reports and the follow-ups file | Fix the comment in a scoped change; decide from the executable triggers meanwhile |
