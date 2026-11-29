Verdict: 0 Critical, 1 Important, 6 Minor, 8 Nit

# Whole-diff adversarial review: mr plan phase M1 (scaffold)

- Worktree `/home/claude/wt/mr-m1`, branch `m1-scaffold` (head `664d4ca`),
  diffed against `claude/project-thread-o0042a` (`2d3b1c2`), `vendor/` excluded
  except for the consistency checks below.
- Inputs: `design/IMPLEMENTATION_PLAN_mr_v0_1.md` (M1, D1-D13, §4, §6),
  `design/TRACE_mr_v0_1.md` (the six M1 rows), and spec
  `mnemonic-refugium@a3897e5:design/SPEC_refugium_mr1.md`.
- Reviewer: an independent subagent. It changed no source and made no commits.

## Gates, re-run by the reviewer (toolchain 1.85.0 from `rust-toolchain.toml`, target dir inside the worktree)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | green. 14 tests plus 1 doctest; 1 ignored (the flag-coverage row, by design) |
| The six M1 TRACE rows by name | all 6 present and passing: `m1_net_coin_type`, `m1_pr_placeholder_constant`, `m1_corpus_provisional_gate`, `m1_scaffold_md_codec_pin`, `m1_scaffold_md_codec_public_api`, `m1_net_main_refused_pr_placeholder` |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | green |
| `cargo fmt --all -- --check` | green |
| `RUSTDOCFLAGS=-D warnings cargo doc --no-deps` (also with `--document-private-items --all-features`, as CI runs it) | green |
| CI simulation: `RUSTFLAGS=-D warnings` over all targets, then `--doc` | green |
| `ci/repro/vendor-freshness.sh` | OK. Offline resolution passes; `vendor/md-codec` matches upstream `be1058f` (433 files); `vendor/miniscript` matches `ff4732e` (98 files) |
| Independent re-vendor: `cargo vendor --locked` into a scratch dir, then `diff -rq` against `vendor/` | identical |
| Vendor tracking | 3,299 files on disk and all 3,299 tracked; 74 crates = 76 `Cargo.lock` packages minus `mr-codec` and `mr-cli`; `vendor/cc/src/target/*.rs` is re-included by `!vendor/**` |
| Synopses (`tests/synopses.txt`) vs spec §7 at `a3897e5` | all 10 byte-identical once whitespace is joined (checked by script). There are only 10 `mr` synopses in §7 |
| Flag-coverage pairs | 176 verb × flag pairs; the TRACE names miss exactly the 3 pairs the implementer filed |
| CI action pins | `taiki-e/install-action@9983c65…` resolves to tag `v2.87.20`, and its manifest lists `cargo-nextest` 0.9.146. `dtolnay/rust-toolchain@1.85.0` exists. All dependency MSRVs are ≤ 1.85 |

`cargo nextest` is **not installed on this box**: `cargo nextest` fails with
"no such command". So the nextest-specific gates were simulated with
`cargo test`; see M6.

## Implementer's deviations: judgement

1. **Corpus gate follows plan §4, not TRACE's wording.** Accepted.
   - Plan §4 is the specific rule: Q35 tags may remain at v0.1.0.
   - The spec lists Pr (Q35) as a separate pre-*v1.0* follow-up from "Layout and vectors (Q1, Q11)".
   - The TRACE row's "while any tag remains" should be reworded (N2). §4's README first-line obligation is not implemented (M3).
2. **Flag-coverage uses `m<phase>_<verb>_flag_<flag>`; 3 pairs unmatched and filed.** Accepted.
   - I confirmed the three misses independently.
   - The entry `mr-flag-coverage-trace-names` is correctly a `v0.1-blocker` that must be settled before M11.
3. **Stub verbs read `--network` from a catch-all.** Accepted as scaffolding.
   - The only effect of the catch-all is that `--network` after the first positional is honoured.
   - I checked `--network` with no value (exit 2), a bad value (exit 2), `--network=` and last-wins.
   - `mr create --help` still works.
   - The catch-all disappears when each verb gets real arguments.
4. **CI on Linux and macOS only.** Accepted for M1.
   - The stated cause (the pin test reads `Cargo.lock` expecting LF) is better fixed with a `.gitattributes` rule than by dropping Windows. That file is also missing for `vendor/` (M1).
5. **`publish = false`.** Accepted.
   - A crate with a git dependency cannot be published to crates.io anyway (D2).
   - Nothing is released before v0.1.0.

## Important

### I1. md-codec is pinned to an unmerged PR head, and the tracker says it has shipped

- **Where:** `Cargo.toml` and `crates/mr-codec/tests/m1_scaffold.rs` pin `be1058f0dcd2…`.
- **Where that commit lives:** `bg002h/descriptor-mnemonic` has it only on `refs/heads/claude/project-thread-o0042a` and `refs/pull/32/head`.
  - `main` is still `18b4a76` (md-codec 0.48.3).
  - There is no `md-codec-v0.48.4` tag (checked with `git ls-remote`).
- **What the plan says:**
  - P0 ends with "md-cli re-pins `=0.48.4`; CHANGELOG, tag `md-codec-v0.48.4`".
  - M1 "Needs P0 rev".
  - §6 says a GREEN expires when the baseline moves.
- **What the tracker says:** `design/FOLLOWUPS.md` `mr-md-codec-unadmitted-split` says "md-codec side shipped in 0.48.4" and "md-codec side resolved in 0.48.4". The `Cargo.toml` comment calls the rev "md-codec 0.48.4". Neither is true yet: the code is reviewed but not merged, tagged or released.
- **Risk:**
  - If PR #32 is squash- or rebase-merged, or its head is amended, the released 0.48.4 is a different commit from the one mr builds.
  - The pin then points at a dead branch head that only a PR ref keeps alive.
  - Nothing tracks the needed re-pin and re-vendor.
- **Fix:** either
  - hold M1's merge until P0 is merged and tagged, then re-pin the rev to the tagged commit and re-vendor; or
  - add a `v0.1-blocker` FOLLOWUPS entry "re-pin md-codec to the merged `md-codec-v0.48.4` commit and re-vendor", and correct the tracker wording to "0.48.4 in review (PR #32), not yet merged".

## Minor

### M1. No `.gitattributes`

- `vendor/` contains CRLF files, for example `vendor/generic-array/src/*.rs` and `README.md`.
- descriptor-mnemonic carries `vendor/** -text` for exactly this reason. Without it, anyone who re-vendors with `core.autocrlf=input|true` will normalise those bytes away from `.cargo-checksum.json`.
  - The freshness script would catch the resulting mismatch, but only after the fact.
- Adding `Cargo.lock text eol=lf` (and the same rule for the vectors JSON, following descriptor-mnemonic's pattern) removes the stated reason for deviation 4, so a Windows leg becomes possible.

### M2. `--network main` is the odd one out in the constellation

- md-cli (`CliNetwork::Mainnet`, which renders as `"mainnet"`) and ms-cli (`Net::Mainnet => "mainnet"`) both spell it `mainnet`.
- The spec's own prose says "mainnet by default".
- Plan D7 chose `main`, and `m1_net_coin_type` now asserts that `"mainnet"` is refused as an unknown network.
- Consequence: a user who types the sibling spelling gets a usage error on every read-side verb.
- Suggestion: accept `mainnet` as the canonical form or as an alias, before M11 (`m11_cli_network`) and the manual chapter fix the spelling for the Go port.
- This is port-visible, so it should be decided rather than defaulted.

### M3. The plan §4 rule on the README's first line is not enforced

- Plan §4: when Q35 tags remain on a final corpus, "the corpus README then says so in its first line".
- `Manifest::derivation_provisional()` exists but nothing calls it, and there is no README or check.
- Harmless while the corpus is empty and non-final. It should be either a gate in `validate()` or the drift test, or a FOLLOWUPS entry, so it is not forgotten at v0.1.0.

### M4. Completeness of the provisional registry is not checked

- `m1_pr_placeholder_constant` claims "Every PROVISIONAL_* item is registered". It only checks that each `Question` has at least one entry, plus `PROVISIONAL_PR`.
- A `PROVISIONAL_*` constant added in M4, M5 or M8 without a `PROVISIONAL` entry would pass. Its vectors would then escape D6 tagging, and the Q1/Q11 release gate relies on those tags.
- Cheap fix: scan `layout.rs` for `pub const PROVISIONAL_` and compare with the registry names.

### M5. The mainnet refusal is not tied to Pr's provisional status

- `Network::check_mint_allowed` refuses `Main` unconditionally.
- D7 says the refusal holds "while `Pr` is `PROVISIONAL`".
- When Q35 closes, the constant changes but the refusal silently stays. That fails closed, which is safe, but it is a hidden second edit.
- A `PR_IS_PROVISIONAL: bool` in `layout`, with a test that ties the two together, would make closing Q35 the one-line change D6 promises.

### M6. The phase-close gate was not run as the plan prescribes

- Plan §3 and CLAUDE.md require a row-scoped `cargo nextest run -E 'test(=<row>)'` whose matched count is quoted in the phase-close commit.
- nextest is not installed here, so "M1 rows 6/6 green" (commit `3f52cec`) cannot have come from that gate.
- The rows do exist and pass: I confirmed each one by name under `cargo test`.
- Either install nextest and re-quote the count, or state in the phase-close note that the count came from `cargo test`.

## Nit

- **N1.** The `layout.rs` doc comment on `PROVISIONAL_PR` lists the SLIP purposes as 13, 17, 10015, 10016, 10022 and 10025. It omits 48': SLIP-0048 uses purpose 48'.
  - The conclusion is unaffected: 499 collides with nothing. The bips README's highest BIP is 461, and SLIP-0043 is indeed absent from satoshilabs/slips.
- **N2.** Reword the TRACE row `m1_corpus_provisional_gate` ("refuses 'final' while any tag remains") to plan §4's "while any Q1 or Q11 tag remains".
- **N3.** The flag-coverage matcher (ignored until M11) is loose in three ways:
  - `test_fn_names` counts any `fn ` text, including in comments and strings;
  - it accepts an empty phase (`m_create_flag_x` matches);
  - an `#[ignore]`d row counts as coverage.

  Tighten these before it goes live.
- **N4.** `README.md` still says "Design only so far". It could now mention the crates.
- **N5.** The `repair` stub exits 1. D9 gives `repair` exit 2 on failure. This is irrelevant until M2/M11; noted so the stub is not copied.
- **N6.** Two weak or vacuous spots:
  - The read-side loop in `m1_net_main_refused_pr_placeholder` only asserts that the D7 text is absent, which any failure satisfies. It should also assert "not implemented yet".
  - The two scaffold rows were never observed RED. That is inherent, since they check the committed workspace, and the RED commit says so.
- **N7.** `!vendor/**` also re-includes anything the earlier rules drop inside `vendor/` (`target/`, `.DS_Store`, `*.swp`, `.claude/`). This only matters if someone builds or edits inside `vendor/`. It is acceptable, and it matches descriptor-mnemonic.
- **N8.** The spec calls this format version "v1" (for example, "reserved flag set on a v1 card"), while `PROVISIONAL_VERSION = 0`.
  - The value is Q1-provisional, so there is no contradiction.
  - A doc line saying that field value 0 is the spec's "v1" would stop M4 from writing "v1" into the value.

## Checked and found correct

- **D7 refusal text.** Byte-identical to the plan; the table's `\|` is Markdown escaping.
- **Where the refusal fires.** On `create` and `upgrade` wherever `--network main` sits, on the bare default, and with `--network=main`.
- **Test networks.** Not refused on signet, testnet or regtest.
- **Read-side verbs.** Never refused.
- **D9 exit codes.**
  - 0 on success, and on `--help`.
  - 2 on clap errors, a bad `--network` value, `--network` with no value, `vectors` without `--out`, and no verb.
  - 1 on refusals and stubs.
  - The repair constants are 0/5/2, matching spec §3.
- **Set id: at least 64 bits.** `PROVISIONAL_SET_ID_BYTES = 8`, plus a compile-time assert.
- **Card digest tag.** `CARD_DIGEST_TAG` is exactly 8 bytes, `"mr1/card"`.
- **Provisional set-id tag.** `"mr1/set"` is 7 bytes and cannot collide with the digest's preimage (they differ at byte 4). Its construction is Q1-open.
- **Version width 3 and value 0, `U` as count, preset id 2 bits (for `none` and `classic`).** The spec fixes none of these; no contradiction.
- **Pr bound.** `PROVISIONAL_PR = 499`, below 512, with a compile-time assert.
- **Coin type.** 0/1/1/1, as spec §3 says.
- **md-codec public-API row.** A real compile-time check of every item listed in spec §9 Q36 and plan §1, with their exact signatures, plus a varint round trip.
- **Pin row.** Checks the manifest, the lock (one md-codec, one miniscript, both at git revs) and the vendored `split_unadmitted`.
- **Drift gate.** Regenerates into `CARGO_TARGET_TMPDIR` and compares file sets and bytes.
- **CI workflow.**
  - It would run: the toolchain is installed by the action and by `rust-toolchain.toml`, and nextest is SHA-pinned with `fallback: none`.
  - Doc tests run separately.
  - Paths in the vendor script resolve from the repo root.
  - `python3` and `git` are present on `ubuntu-latest`.
- **Cross-repo companion.** `refugium-q17-unadmitted-split` exists in descriptor-mnemonic at `be1058f` and cites `mr-md-codec-unadmitted-split` back.

## Housekeeping note

While probing `mr vectors --out` I ran it with the path `/nonexistent/zz/yy`. It created the directory (the session runs as root) and wrote an empty `manifest.json` there. The sandbox's safety check blocked my removal of `/nonexistent`, so the directory remains. Delete `/nonexistent/zz/yy/manifest.json` and its directories by hand. The behaviour itself is not a defect: `create_dir_all` on an explicit `--out` is intended.
