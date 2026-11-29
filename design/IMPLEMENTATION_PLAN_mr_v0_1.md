# IMPLEMENTATION PLAN — `mr` v0.1 (Refugium `mr1` codec and tool)

> **Status: FROZEN at M15** (2026-10-06, process audit
> `AUDIT_mr_spec_and_fix_process.md` §6 item 5, option (a), approved by
> Brian). This plan records phases P0 to M15 and is no longer updated:
> its phase text does not describe what was built after M15. It was last
> brought in line with the spec at spec PR 35 (the purpose number
> 270028; D6, D7, D13).
>
> **Since spec PR 36**, these are the record of how spec changes reach
> the build (not this plan):
> - in this repo, for every spec PR: the spec's own "**Build impact**"
>   notes in each PR's status entry, the errata E-entries in
>   `design/SPEC_ERRATA_mr_v0_1.md`, and the rows of
>   `design/TRACE_mr_v0_1.md`, whose quotes
>   `scripts/trace-quote-check.py` checks against the current spec (known
>   misses in `scripts/trace-quote-allowlist.txt`; line numbers are not
>   checked);
> - outside this repo, from spec PR 58 on: the spec thread's numbered
>   build-impact note for each merged spec PR
>   (`handoffs/<round>/spec-prNN-build-impact.md` in the project's shared
>   folder, where the spec thread wrote one: PRs 58, 63, 64, 65 and 67 so
>   far, not PR 59);
> - adopted 2026-10-06 (the audit's rule, starting with spec PR 64's
>   items; none written yet when the plan was frozen): one
>   `design/FOLLOWUPS.md` line per numbered build-impact item, with status
>   `owed-to-build` until its GREEN commit closes it. Until those lines
>   exist, a build-impact item's state is in the build threads' fix lists,
>   FOLLOWUPS' open entries (e.g. `mr-jf8-build-spec-items`) and commits;
> - `scripts/trace-quote-allowlist.txt`: a spec PR that rewrites text a
>   TRACE row quotes adds an entry for each row it strands, which is the
>   record that the row is owed an update.
>
> The spec still wins wherever it and this plan disagree. The status
> below, and the spec heads and anchors it names, are the plan's history;
> no claim in it that the plan or TRACE was checked against a spec head
> (`90ce628`, `9c0dc44` or any other) holds for the current spec.
>
> **History, not a current claim.** The plan was R0 GREEN at r5 (r5: 0C/0I/6M/2N, folded, fold map §12), re-anchored to spec `a3897e5` (PR #1's reviewed head; §11) and again to **`5a12acd`** (PR 4, merged at `6901ff0`; §14), which added phase **RA** (§3) before M10b (R0 GREEN at r2, §14; built and merged at `c0c0eea`), and again to **`e69c7f1`** (spec PR 6's head, merged on master at `5adba54`; it holds PR 5, merged at `eef1a62`, and the owner's Q11 ruling), which added phase **RB** (§3, §15) before M10b (R0 GREEN; built, whole-diff review r2 GREEN, merged at `bbcd8fa`), and again to **`90ce628`** (spec PR 7's head, reviewed through r51, **not merged**; the spec file is taken from the fetched branch: the E35-E37 fold and the Q11 lever ruling), which adds phase **RC** (§3, §16) before M10b (R0 GREEN at r2), and during RC's build to **`9c0dc44`** (spec PR 7's head, reviewed at r52, **not merged**: E38-E42 folded), which adds RC stage C (§3 RC, §16); RC is built on `rc-impl` (see "RC build status"), whole-diff review pending. R0 r1-r4 folded (maps §7-§10). Rule-to-phase trace: `design/TRACE_mr_v0_1.md` (1,330 active rows then; M3 whole-diff reviews r1 and r2 folded, map §13). Author: the "Build process" thread,
> 2026-09-28. R0 r1 (`agent-reports/R0-mr-v0_1-plan-r1.md`: 0 Critical,
> 6 Important, 13 Minor, 4 Nit) is folded here; the fold map is §7.
>
> **Normative source:** `design/SPEC_refugium_mr1.md` on master. The
> spec wins: where this plan and the spec disagree, the plan is the
> defect. **Citations are by section and a quoted phrase**, which survive
> folds; line numbers appear only in `design/TRACE_mr_v0_1.md`, where
> they are historical (see the status above).
>
> **Baseline (history; the current pins are in `Cargo.toml`, md-codec
> 0.48.4 at `6cf6599`):** descriptor-mnemonic `18b4a76`
> (md-codec 0.48.3, md-cli 0.20.3); rust-miniscript `ff4732e`;
> mk-codec 0.5.0 (crates.io). **A GREEN EXPIRES:** before each phase is
> dispatched, re-check the spec head and the baseline, and re-run R0 on
> any phase whose inputs moved.

## 0. What this plan settles, and what it defaults

*Default* marks a choice the spec leaves open; each is a port-visible
decision the Go port must copy.

| # | Decision | Choice | Why |
|---|---|---|---|
| D1 | Where the code lives | This repo, a cargo workspace with `crates/mr-codec` (library, no CLI deps) and `crates/mr-cli` (binary `mr`). The split is *default*; §8 names only "new repo `mnemonic-refugium`, depending on md-codec" | mirrors md-codec/md-cli; the Go port and tests use the library alone |
| D2 | How mr gets md-codec | `git` + `rev` dependency on `bg002h/descriptor-mnemonic`, the same `[patch.crates-io] miniscript` rev `ff4732e`, and a committed `vendor/`. The vendor-freshness job hand-grounds both git sources (they carry no registry checksum; md-cli's F-354 comment) | md-codec ≥ 0.48 is unpublishable while it patches miniscript to a git rev |
| D3 | BCH string layer | mr's own thin wrapper over md-codec's public `polymod_run`, `hrp_expand` and `decode_regular_errors`, with `MR_REGULAR_CONST = 0x085d21404aee15059` | md-codec's create/verify hard-code md's residue and `codex32.rs` hard-codes `md`; the mk-codec pattern. R0 r1 recomputed all three residues and the four pinned vectors |
| D4 | Template text → md1 `Descriptor` | mr's `@j` lexer (built in M3) refuses a repeated `@j` (md-codec would silently split it into two placeholders, and the round trip cannot see it), computes the Liana xpub for `UNSPENDABLE(liana)` (md-codec recognises the derived xpub, not the literal text), then substitutes a concrete key expression for each `@j` and calls md-codec's public `descriptor_route::descriptor_from_text`. `create` uses the real keys at the convention paths it builds (`[fp/Pr'/coin'/(32r+i)']xpub/<0;1>/*`); keyless `units <template>` uses synthetic keys (md-cli's `substitute_synthetic` pattern). mr owns only a small `@j` lexer. The lexer and md-codec's round trip certify the template's **shape** only; typing, sanity and timelock mixing are checked by M6's rules | `descriptor_from_text` already recognises `UNSPENDABLE(liana)` and NUMS keys and self-checks by round trip; moving md-cli's 4.9k-line parser (R0 r1 I2) is not needed. `compose` cannot parse the preset strings |
| D5 | BIP-85 | hand-rolled in mr-codec on `bitcoin::bip32` + `hashes::hmac<sha512>`, pinned by BIP-85's BIP39-application vectors at 12, 18 and 24 words | no bip85 crate in the constellation; no new dependency |
| D6 | Provisional inputs | Q1 (version width, U encoding, set-id hash), Q11 (row layout rest, preset-id width, chunk layout) and **Q35 (the Pr purpose number)** live in one `layout` module as `PROVISIONAL_*` items. Every vector that depends on one is tagged `"provisional": ["Q1"|"Q11"|"Q35"]`. Closing Q1's widths or Q35 is a constant change; closing Q11's field *order* is a parser change in M5/M8. **Q11 and Q1 are closed** (owner rulings 2026-09-29 and 2026-10-04, "Keep both"): their constants are normative, without the `PROVISIONAL_` prefix (`VERSION_BITS` 3, `VERSION` 0, `SET_ID_HASH`, `SET_ID_TAG` `"mr1/set"`, `SET_ID_BYTES` 8), and no vector carries a `Q1` or `Q11` tag; `Question::Q1` is retired (spec PR 28 build). **Q35 is closed** (owner 2026-10-05, spec PR 35): the purpose number is `layout::PURPOSE_NUMBER` = 270028, carried in the header; every `Q35` tag, the corpus README notice and `PROVISIONAL_PR` are retired (spec PR 34/35 build) | lets the phases proceed now without calling any vector final |
| D7 | Mainnet | `--network` defaults to `main` as the spec says. ~~While `Pr` is `PROVISIONAL`, `create` and `upgrade` refuse `main`~~: retired by spec PR 35 (the purpose number 270028 is on the card), so `create` and `upgrade` mint mainnet cards and a run with no `--network` is a mainnet run; the one network refusal left is §7's TLV hand-out with `--network` not given | §9 Q35, closed 2026-10-05 |
| D8 | ms1 input | **Q20 is closed in the spec** (`a3897e5`, §9 Q20, §1a "ms1 is not BIP 93's `ms`"; recon `agent-reports/Q20-ms1-framing-recon.md`): a seed plate is a single string, threshold 0, id `entr`, `0x00 ‖ entropy`, confirmed in ms-codec 0.10.0, and crates.io 0.9.0 has the same decode surface. M10a depends on `ms-codec = "0.9"` from crates.io (the spec: `mr` depends on a published release, 0.9.0 or later; a registry pin, so not a third git source), calls `decode` and `inspect`, and turns on bip39's `all-languages` feature. The spec adopted the recon's four defaults: (a) the `0x02 ‖ language ‖ entropy` kind is accepted and derived in the plate's language from the U+0020-joined NFKD sentence, the language byte mapped from ms-codec's `MNEM_LANGUAGE_NAMES` to bip39's `Language` **by name** (the orders differ), pinned by a test and by the spec's Japanese and Spanish vectors; (b) a `0x03` hashlock-preimage plate is refused; (c) a K-of-N share is refused ("combine the shares first"); (d) `mr` builds the BIP 93 master-seed refusal from `inspect` and ms-codec's error kinds. The spec added, as *defaults*: **`--accept-seed-language <n>`**, the per-seed consent every verb that takes `--seeds` requires before it derives a seed in a language other than English (a `0x02` plate, a `0x00` plate read in another language, or words from another list), with a pinned warning; **`--seed-language <n>=<lang>`**, which reads a `0x00` plate (or words valid in several lists) in the named language; `create` and `upgrade` refuse by default a `0x00` plate the run shows to hold a non-English seed; typed words match accent-stripped and by 4-letter prefix in the Latin-script lists; duplicate seeds merge on the derived BIP-39 seed. None of this is gated: the rows are decided | the framing is a source fact; the spec's rules are traced as ordinary M10a-M13b rows |
| D9 | Exit codes | `repair`: 0 / 5 / 2 as the spec pins. Every other verb follows md-cli (`main.rs:891-905`): 0 success, 2 usage error (clap errors and bad-argument values), 1 any other refusal or error (*default*, pinned in `exit_codes.rs` for the port) | the spec defines codes only for `repair`; matching md-cli keeps the constellation consistent |
| D10 | Display separators | whitespace and `-` are stripped **anywhere** in the input, including before and inside the `mr1` prefix, before any check; `,` is not a separator and is refused as a character (*default*; matches neither md-codec, which strips whitespace and `-` only after `md1`, nor md-cli, which also strips `,`; separators carry no symbols, so integrity is unaffected) | the spec's string layer is silent |
| D11 | Liana internal key per member | **Every verb renders a member through one mr function** (`render_member`). It takes a **fully keyed** descriptor that mr assembles first from the seated keys plus the card's Pubkeys TLV entries (seating step (a0)), since md-codec refuses to derive with any `@N` unkeyed (`MissingPubkey`, spec r34 N-2); it gets the rust-miniscript descriptor from md-codec's conversion and replaces its internal key; addresses, descriptors, policies and export objects are all derived from that result, never from md-codec's `derive_address` or `to_miniscript_descriptor*` directly for a `tr` member. mr builds `UNSPENDABLE(liana)` for member (e, s) itself: xpub from md-codec's public `liana_unspendable_xpub`, derived along `/c/*` and `/c+1/*`, substituted into the rust-miniscript `Tr` it gets from md-codec's conversion. md-codec is not changed (its own spec mandates `<0;1>` for md1) | the spec: "`mr` takes the xpub from `liana_unspendable_xpub` and derives `/c/*` and `/c+1/*` itself"; md-codec's private `build_liana_internal_key` is unreachable with member chains (R0 r1 I3) |
| D12 | Developer verb | `mr vectors --out DIR` exists, hidden from `--help`; if the toolkit manual's flag-coverage lint counts hidden verbs, the chapter lists it in a developer appendix (checked when the chapter is written) | the spec does not define it |
| D13 | `Pr` | ~~`PROVISIONAL_PR = 499`~~, replaced by spec PR 35: `PURPOSE_NUMBER = 270028`, written in the header as an md1 LP4-ext varint under the path-convention flag; the decoder refuses any other value | Q35 closed (owner, 2026-10-05) |

## 1. Machine-verified facts (do not re-derive)

Resolved against the baseline by recon and R0 r1, 2026-09-28:

- md-codec public, reusable as is: `bch.rs:63 polymod_run`, `bch.rs:72 hrp_expand`, `bch.rs:7 GEN_REGULAR`, `bch_decode.rs:411 decode_regular_errors` (caller supplies `polymod ^ target`; `None` above 93 symbols or 4 errors), `encode.rs:198 encode_payload_unadmitted`, `codex32::wrap_payload`, `decode.rs:66 decode_payload` / `:73 _with_opts`, `encode.rs:289-321` grouping helpers, `origin_path.rs` (`PathComponent`, `OriginPath`, `PathDecl`, `PathDeclPaths`), `bitstream` `BitReader`/`BitWriter`, `varint::{read_varint, write_varint}`, `identity.rs:40/76/191` ids, the `derive_address` method (`derive.rs:92`), `descriptor_route.rs:117 descriptor_from_text`, `nums.rs:50 liana_unspendable_xpub`.
- `to_miniscript.rs` conversions and `derive_address` are reusable **except for any `tr` member with an `UNSPENDABLE(liana)` internal key**: `to_miniscript_descriptor_with_network` recomputes the Liana xpub over the member's own leaves (l.441-444; the spec computes it once over the template as written) and derives it along the hard-coded `[0, 1]` (`build_liana_internal_key`, l.529, private). Called directly for a member with c ≥ 2 or with a leaf removed, they give a well-formed, wrong address. D11's `render_member` is the only route.
- An unadmitted single md1 string already exists as `codex32::wrap_payload(encode_payload_unadmitted(d))` (the spec names that route). Only `chunk::split` (l.241, calls the admitting `encode_payload` at l.246; its id at l.249 is already unadmitted) needs an unadmitted twin.
- `tlv.rs` keeps unknown tags in `TlvSection.unknown` and re-emits them; the reader rolls back ≤ 7 trailing bits and checks only that they are zero. mr enforces the closed tag set and the 0-4-bit single pad itself.
- mk1 input: md-cli uses `mk-codec = "0.5"` from crates.io (no md-codec dependency of its own).
- No ms-codec and no bip85 crate in descriptor-mnemonic's `Cargo.lock`.
- md-cli pins `md-codec = "=0.48.3"`; P0 adds one function and changes none, so under Cargo semver it is a **patch** release (0.48.4) and md-cli re-pins.
- This repo's `scripts/regtest-spend/` already ran the §7a sweep on Core 25.0 and 30.99 (`agent-reports/SPENDTEST-mr1.md`).

- **bip39 2.2.2** (checked on that version; crates.io also has 2.3.0 and 3.0.0, so mr pins `=2.2.2`): the `all-languages` feature carries the 10 BIP-39 wordlists byte for byte, already NFKD; the seed is the canonical words joined by U+0020 with an NFKD passphrase; all 240 trezor `vectors.json` vectors reproduce. Language names are `SimplifiedChinese` / `TraditionalChinese` etc. and there is no `FromStr`. `parse` / `language_of` choose a language without the checksum and return `AmbiguousLanguages` for sentences valid in two lists, and `words_by_prefix` misses matches in unsorted lists, so **mr's word matcher builds its own per-list index** and derives through `from_entropy_in` and `to_seed`.
- Simplified and traditional Chinese share exactly 1,275 words, all at the same index; in the six Latin-script lists the accent-stripped words and their 4-letter prefixes are unique.
- ms-codec's Mnem language table order is english, japanese, korean, spanish, chinese-simplified, chinese-traditional, french, italian, czech, portuguese; the M10a mapping test pins all ten bytes to bip39 `Language` by name.

## 2. Milestones at a glance

| Phase | Where | What | Needs | Gate |
|---|---|---|---|---|
| **P0** | descriptor-mnemonic | md-codec 0.48.4: `chunk::split_unadmitted`, FOLLOWUPS companion | — | own plan + R0 + whole-diff review in that repo |
| **M1** | here | workspace, CI, vendor, `layout` module, errors, exit codes | P0 rev | — |
| **M2** | mr-codec | string layer and `repair` core | M1 | — (frozen) |
| **M3** | mr-codec | unit walk and member evaluator over a decoded md1 tree | M1 | — |
| **M4** | mr-codec | header codec | M2 | Q1 |
| **M5** | mr-codec | rows and slot-table presets | M3, M4 | — (Q11 ruled) |
| **M6** | mr-codec | embedded payload, P⁺, and the whole §3/§4 decode checklist | M3-M5 | — (Q35 closed: 270028, spec PR 35) |
| **M7** | mr-codec | identity: digest and set id | M6 | Q1 |
| **M8** | mr-codec | chunked cards | M6, M7, P0 | — (Q11 ruled; RB sets version 15) |
| **M9** | mr-codec | §6 guardrails engine | M3, M6, M7 | — |
| **M10a** | mr-codec | seeds (ms1 kinds, wordlist languages), letters, BIP-85, hot-seat test, keys, seating (incl. (a0)), kits (incl. C1 extras), bundle child rules | M6, M7, M9 | — (merged) |
| **RA** | mr-codec | re-anchor the merged M3-M10a code to spec `5a12acd` (§3 RA): bundle order, md1 version, chunk count, 2016 · ρ, one-sided 660 s tests, seat check, per-device registrability, `--heir-holds-hot-path` kits | M10a | — (merged at `c0c0eea`; stage E closed by the E32 ruling) |
| **RB** | mr-codec | re-anchor the merged M3-M10a code to spec `e69c7f1` (§3 RB): the Q11 ruling (chunk version 15, card version 7 reserved, decode step (0), set-rule order), repeated placeholder as a decode rule, hash fragments, the counting reading and quorum, one closed "within"/"under", `verify`'s stub check, heir refusal order, texts | RA | — (merged at `bbcd8fa`) |
| **RC** | mr-codec | re-anchor the merged M3-M10a code to spec `90ce628` (§3 RC): the deadline tie under `--min-lead 0`, the restored refused-removal vector, the block-cancel vector's inputs, kit-note placement confirmed, the RB r2 leftovers (day counts and bit counts grouped, a doc comment) | RB | spec PR 7 merged at `90ce628`, or re-checked |
| **M10b** | mr-codec | hot-child floor and history | RC | — |
| **M11** | mr-cli | `decode`, `verify`, `repair`, `units`, `member`, `address`, `current` | M2-M9, M10a, RA, RB, RC | — |
| **M12** | mr-cli | `export` | M11 | — |
| **M13a** | mr-cli (+ mr-codec kits: the admitted-roles report) | `create` | M11, M12, M10b | D7; E32 (one row) |
| **M13b** | mr-cli (+ mr-codec kits: the `upgrade`-mode rerun) | `upgrade` | M13a | — |
| **M14** | here | Core regtest end-to-end | M13a, M13b | — |
| **M15** | Brian's devices | signet rehearsal (issue #2) | M13a | Q4, Q5, Q13 |
| **v0.1.0** | | tag | M1-M14 | Q1 closed (owner 2026-10-04, "Keep both"; spec PR 28) (Q11 is ruled, its lever sub-item too: owner 2026-09-29 05:37); Q35 closed (owner 2026-10-05, spec PR 35: the purpose number 270028), so no vector is provisional (§4); the M15 rehearsal's re-mint at 270028' is FOLLOWUPS `mr-m15-remint-at-270028` |

**Why this order.** The unit walk (M3) comes before the header and row
codecs because row decode rules ("an operation on a missing target",
"`off` on the root unit", "U differs from the walk's unit count") need
it. Every decode rule that crosses layers is collected in M6, after the
payload exists. Guardrails (M9) come before kits (M10) because the heir
kit refusal uses §6's open test. Read-side verbs come before `create`
because recovery is the product's reason to exist and `create` reuses
their checks. Nothing up to M14 needs Brian; M15 does.

**Out of v0.1:** successor mode and rotation (Q28,
`design/DRAFT_refugium_rotation.md`, must ship before v1.0; v0.1 decode
refuses the reserved successor and floor flags); ground seat tags (Q30);
the Go port in the SeedHammer fork (its own plan once the corpus is
final); SLIP-0173 (Q7, no code impact).

**In v0.1, alongside M11-M13:** the `mr` chapter of the toolkit manual
(`bg002h/mnemonic-toolkit` `docs/manual/`), per the constellation's
manual-mirror rule; each verb's PR updates it, including the 13
`--seed-language` / `--accept-seed-language` / `current --min-lead`
flag rows the spec added at `a3897e5`, and `--heir-holds-hot-path` on
`create` and `upgrade` (added at `5a12acd`).

## 3. Phases

Every phase is TDD: its RED rows are written and committed failing
first, GREEN in the same phase. The RED rows of each phase are the rows
of `design/TRACE_mr_v0_1.md` assigned to it; the phase text below names
the highlights. Build gate per phase: `cargo nextest run --locked -p
<crate>`, `cargo fmt --check`, `cargo clippy --locked --all-targets --
-D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace
--no-deps --document-private-items --all-features` (CI's doc job; from
RB on), plus a row-scoped run `cargo nextest run --locked -E
'test(<phase-prefix>)'` whose matched count is quoted against the
phase's TRACE row count in the phase-close commit. A short or empty
count is a FAIL.

### P0 — md-codec 0.48.4 (descriptor-mnemonic, its own plan)

- A plan in descriptor-mnemonic's `design/IMPLEMENTATION_PLAN_*`
  convention, its R0 loop and whole-diff review.
- `chunk::split_unadmitted` behind a shared inner function; `split`
  unchanged. RED: identical output to `split` on the whole corpus;
  success on an F-217 shape `split` refuses.
- FOLLOWUPS companion entry for Q17 citing this plan; a note that the
  Liana key stays `<0;1>` in md-codec and mr derives its own (D11).
- md-cli re-pins `=0.48.4`; CHANGELOG, tag `md-codec-v0.48.4`.

### M1 — scaffold

- Workspace (resolver 3, edition 2024, MSRV 1.85, `rust-toolchain.toml`
  1.85.0, lints), `vendor/` and a vendor-freshness job grounding both
  git sources, nextest CI, fmt, clippy, doc, `opt-level = 2` test/dev
  profiles.
- `layout` module with the D6 provisional items; `Network` with coin
  type; `mr_codec::Error` with one variant per refusal class carrying the
  spec's pinned text; D9 exit codes.
- The vector generator skeleton (`mr vectors --out DIR`, D12) and the corpus drift gate (§4); each later phase adds its families.
- A **flag-coverage test**: parses the §7 synopses copied into
  `crates/mr-cli/tests/synopses.txt` and fails if any verb × flag has no
  `cmd_<verb>` test row (runs from M11 on; M1 lands it red-skipped).

### M2 — string layer (§3 "String layer", frozen)

- BCH create/verify with `MR_REGULAR_CONST`; a drift test re-deriving
  md1's, mk1's and mr1's residues from their SHA-256 domain strings.
- Wrap/unwrap: mixed case refused, D10 separators, > 93 symbols refused
  before BCH, ≤ 80 data symbols.
- `repair` core: up to 4 substitutions per string, positions mapped from
  `decode_regular_errors`' indexing to "0-indexed from the first symbol
  after `mr1`", atomic over a chunk set, exit 0/5/2.
- RED: the four pinned 16-zero-symbol vectors; ports of md-codec's
  `bch_adversarial`, `bch_exhaustive_sweep`, `mixed_case_reject`,
  `indel_reject_contract`.

### M3 — unit walk and member evaluator (§5, §5a)

Works on a decoded md1 `Descriptor` plus an in-memory row table, so it
needs neither the header nor the row codec. It also builds D4's `@j`
lexer (repeated `@j` refused; Liana xpub computed) and D11's
`render_member`.

- Unit walk: splits (`or_b/or_c/or_d/or_i`, `andor`, flattened `tr`
  leaves), conjunctions, wrappers; `thresh`/multi opaque; the root unit
  and the script-less root unit; 1 ≤ U ≤ 16.
- Evaluation for (e, s): ops in unit order, removals last and innermost
  first, the removal table, the add-wait / add-deadline rewrite (with
  rust-miniscript typing), values, clamping, `D_k(e)`, per-member and
  per-kind validity, E_s.
- Branch `c = 2(S·e+s)`; split-chain descriptors; BIP-388 policy;
  dropped-key renumbering with its printed map; D11's per-member Liana
  key.
- RED: the spec's unit and member vector families (§5a), the Liana
  vectors at (0,0) and `<64;65>` checked by independent derivation,
  **addresses and descriptors of `-tr` members with c ≥ 2 and of a
  leaf-removing row** pinned against an independent rust-miniscript
  derivation (TRACE `m3_render_liana_*`), each
  preset's unit list, and property tests (random rows over the preset
  templates: every valid member is sane miniscript; rows never add a key
  or a path).

### M4 — header codec (§3 "The card")

- Field order and widths as §3: version, 12 flags, LP4-ext varints
  (non-minimal refused), fixed 32-bit time fields, horizon plus reserved
  floor bit, U, S−1, own-wallet marks and consents, m−1 and the 4-bit
  seat map (identity → flag bit 11; a written identity map refused),
  bundle list (kinds 0-2; kind 3 refused), rounds.
- The decode rules that need only the header: reserved flags, horizon
  0..10, own-wallet with S = 1 or no marks, bundle repeats, rounds
  without convention / zero / unsorted / overflow, delta 0, anchor
  ranges. Rules that need the payload (the seat-letter flag with n > 16,
  whose m is the payload's n; a rounds seat not below n; bundle
  child-letter rules; delta and anchor presence) are M6's and M10's, and
  a kind-0 self reference is M7's (it needs the set id).
- Version width and value: 3 bits, value 0 (the format the spec calls v1),
  normative since the owner closed §9 Q1 (2026-10-04); U is written as
  itself (normative since `5a12acd`).

### M5 — rows and slot-table presets (§5a, §5b)

- U-bit change mask, 4-bit opcodes 0-9 (10-15 refused), zigzag signed
  arguments, unsigned waits.
- `none` and `classic` expansion (using M3's unit list); preset form
  canonical (rows equal to a preset refused, S mismatch refused, rows
  form with S = 1 refused).
- Row structure rules via M3: an operation on a missing target, `off`
  on the root unit, add-wait/add-deadline on a `sortedmulti` or
  `sortedmulti_a` unit, non-keep on a script-less root unit, to-wait on
  a unit with both `after` kinds, argument ranges.
- Q11-provisional: the rest of the row layout and the preset-id width.

### M6 — embedded payload, P⁺, and the decode checklist (§3, §4)

- Carried bits = `encode_payload_unadmitted(decode_payload(P⁺))` with the
  path declaration emptied **and the md1 header's divergent bit
  cleared**; pad 0-4 bits (single) or ≤ 7 (chunked).
- Closed TLV set 0x01-0x03; 0x00 refused; 0x03 refused under the
  convention; unknown tags refused.
- P⁺ rebuild at `m/Pr'/coin'/(32r+i)'`; "the convention written out"
  refused; a test proves raw `decode_payload` on the carried P gives the
  BIP 48 paths (never feed P to stock md-codec).
- Cross-layer decode rules: U and m agreement with the walk and n; a
  rounds seat not below n; use-site exactly `/<0;1>/*`; `older()` bit
  layout; timelock mixing per spending path; `total_bits` ≤ 20,480;
  epoch-0 validity; delta and anchor presence per kind.
- Refusal order, pinned (M5 whole-diff fold, review m3): (1) the header
  (`header::decode` with `rows::CardRows`), (2) U against the walk, (3)
  `rows::resolve` on the walk's units, (4) the evaluator
  (`Evaluator::from_walk`). A row with no spending path is not refused
  here: `from_walk` keeps the other slots (FOLLOWUPS `mr-m6-rows-resolve`).
  RED: `m6_pay_vec_refusal_order`, a card that fails at more than one step
  and is refused at the first.
- Epoch-0 validity skips every slot with `Evaluator::slot_refusal(s)` set
  (M5 r2 review m1): a no-path row is P, so its card decodes and only that
  slot is named. RED: `m6_pay_no_path_slot_card_decodes`.
- RED: the F-217 decode vector (mint-refused, decode-accepted, prints
  the (0,0) md1 with a warning); an out-of-set TLV; a single string with
  5 extra zero bits refused. Q35-provisional: every P⁺ vector.

### M7 — identity (§3 "Identity")

- Card digest `SHA-256("mr1/card" ‖ u32be(Lh) ‖ u32be(total_bits) ‖ H ‖ P ‖ pad)[..8]`, independent of chunking.
- Set id: the frozen preimage; hash, tag and truncation
  `SHA-256("mr1/set" ‖ preimage)[..8]`, 64 bits (normative since §9 Q1
  closed, 2026-10-04).
- RED (on H's layout, Q1-provisional when written, now closed): Lh ≡ 1 mod 5; Lh +
  total_bits ≡ 0 mod 8; single vs chunked equality (with M8); network
  independence.
- Landed (branch `m7-identity`): `mr_codec::identity`
  (`set_id`, `card_digest` and their preimages, over decoded parts, the
  API M8 calls), `Header::encode_set_id_form`, `Card::set_id` /
  `Card::digest`, and the kind-0 self-reference refusal at checklist step
  3 (errata E24, E20). The hash is `SET_ID_HASH` (named
  `PROVISIONAL_SET_ID_HASH` until the spec PR 28 build)
  (`PrefixedSha256`: SHA-256 with a byte prefix (not BIP-340 tagged
  hashing), `"mr1/set"`, 8 bytes; Q1, closed 2026-10-04). The tests check every id against an
  independent oracle built from the spec's text (`tests/m7_common`,
  `sha2`). Single vs chunked equality is checked on M6's unframed chunked
  form; M8 re-asserts it with framed chunks (FOLLOWUPS
  `mr-m8-identity-framed-chunks`).

### M8 — chunked cards (Q11-provisional)

- Split and reassemble, atomic repair across chunks, pad ≤ 7 bits after
  P; the (0,0) md1 of a large card printed through P0's
  `split_unadmitted`.
- The set id and digest of a chunked card come from `Card::set_id` /
  `Card::digest` of the decoded card, never from framed bits; TRACE
  `m8_chunk_vec_digest_single_eq_chunked` re-asserts M7's single vs
  chunked equality over framed chunks (FOLLOWUPS
  `mr-m8-identity-framed-chunks`).
- Deferred from M2 (whole-diff review Minor-2): the three cross-chunk
  header cells of md-codec's `bch_adversarial` (md T2e count mismatch,
  T2f index gap, T2g chunk-set-id mismatch) need the Q11 chunk header, so
  they are ported here: TRACE `m8_chunk_repair_count_mismatch`,
  `m8_chunk_repair_index_gap`, `m8_chunk_repair_set_id_mismatch`, each a
  refusal of the whole set with no partial output (FOLLOWUPS
  `mr-m8-bch-adversarial-header-cells`). M8's review checks they landed.
- Landed (branch `m8-chunks`, RED `7a48fb7`, GREEN `9a2ad7e`):
  `mr_codec::chunked` (the Q11-provisional chunk layout of errata E25:
  content, a 37-bit header with md-codec's widths, a content-bound 20-bit
  chunk-set id, canonical slicing of at most 45 bytes into 2 to 64
  chunks; `frame`, `check_set`, `decode_chunks`, `decode_strings`,
  `encode_card_chunked`, `encode_card_strings`), `card::decode_card_bits`
  with an exact chunked pad (`card::chunked_pad`), and
  `repair::repair_chunks` / `repair_card` (atomic over the set, exits
  0/5/2). The tests check every chunk string against an independent
  oracle (`tests/m8_common`). The CLI wiring is M11's (FOLLOWUPS
  `mr-m11-cli-chunked-cards`).

### M9 — guardrails (§6)

- `--accept-set-end` also prints "funds at this row then leave by a new set, §7a" (TRACE `m9_guard_set_end_override_print`).
- One function per guardrail returning a verdict plus its override flag:
  open, own-wallet, reorder, lock-up, far lock, deadline, beyond horizon,
  minimum deposit, unlocked-path warning, template-`older()` warning,
  set end, upgrade and old md1 copies, unengraved, Δ shown as a
  duration.
- Exact integer arithmetic at the spec's 9/10/11-minute rates; the
  own-wallet test over piecewise-linear breakpoints plus midpoints; a
  tie is "not before".
- Tip check (180 days off the built-in anchor), never reading the clock.
- RED: one row per guardrail per verdict from the spec's worked numbers
  (e.g. `after(952560)`, Δ = 26,280, tip 900,000 → e_hi = 22).
- Landed (branch `m9-guards`, RED `a921954`, GREEN `dc0d44d`):
  - `mr_codec::paths`: member paths, correspondence to slot 0, openings
    on one axis at 540/600/660 s per block, and the exact decision
    points.
  - `mr_codec::guard`: one function per guardrail returning a `Verdict`
    with its flag; e_hi and the scan cost; the member row check, the
    duplicate-row rule and `writer_policy`; the warnings and the closing
    prints.
  - `mr_codec::tip`: anchors, the 180-day check and integer-only dates.
  - `mr_codec::cost`: per-path input weight, self-checked against
    `max_weight_to_satisfy`.
  - `corpus_m9`: nine vectors.
  - Whole-diff fold (RED `23c7fe8`, GREEN `1a6b7ee`; §13 "M9 whole-diff
    fold"): `thresh` costed per subset, a tenth vector
    `m9_cost_vec_thresh`. Fold r2 (RED `d74d4dc`, GREEN `79cd90e`): the
    common-rate rule for path comparisons (E28), the `thresh` backstop,
    per-leaf costing. Fold r3 (RED `45a905c`, GREEN `a77154b`): the
    backstop made one-sided, an unsignable `thresh` subset refused by
    name.

  `rows::writer_table` now runs the tip-free row checks (FOLLOWUPS
  `mr-writer-table-partial-policy`, resolved). The verbs and the flags are
  M11-M13's (FOLLOWUPS `mr-m11-m13-guard-flags`). The defaults are errata
  E26 and E27.

### M10 — seeds, keys, seating, kits (§4 mk1 seating, §5c)

Split for reviewable diffs (TRACE: M10a 191 rows, M10b 48): **M10a** is
everything below, including the hot-seat structural test and BIP-85
child derivation (seating step (d), the hot seat's extra plate and the
bundle child rule need them); **M10b** is the hot-child floor and
history rules (`--retire-child`, `--first-hot-child`, `--hot-on`,
`--compromised`). The base hot-child search (first free letter above
the floor, and its "no free letter" refusal) is the owner's ruling and
stays in M10a with a floor of 0; M10b adds the floor. M10a's hot-child search API takes the history-input set from the start (empty in M10a); when M10b makes a history input mandatory, M10a's five hot-child vectors gain `--first-hot-child`.

- Non-English seeds are spec-mandated: bip39 `all-languages` and NFKD; check wordlist behaviour against the authoritative BIP-39 lists (e.g. the 1,275 words shared by simplified and traditional Chinese; exact-match-only CJK input) before coding the matcher.
- Seed letter = top 4 bits of entropy, in any wordlist language (the
  block is word 1's index range in the seed's own list; a non-English
  seed's letter is printed with that range and the block's 128 words);
  12-word refusal with `--accept-12-word <n>`; positional passphrases;
  duplicates merged on the **derived BIP-39 seed** (after the
  passphrase), so the same entropy in two languages is two seeds of one
  letter.
- ms1 plates per D8: the `0x00` and `0x02` kinds; the `0x03`, K-of-N and
  BIP 93 master-seed refusals; `--seed-language <n>=<lang>`; the
  non-English consent `--accept-seed-language <n>` (refusal, pinned
  warning, kit note, "give this plate as …" note, and the recovery hint
  "seed <n> matches seat <i> when read as <language>"); typed-word
  language matching (NFKD, accent-stripped and 4-letter prefixes in the
  Latin-script lists, canonical sentence, "seed <n> read as …", the
  several-lists rules). RED: the Japanese and Spanish `0x02` vectors and
  the accent-less Spanish words vector.
- BIP-85 (D5); hot-seat structural test and its vectors; bundle
  child-entry decode rules (they need the tree and the hot-seat test);
  the same-seed guardrail.
- mk1 plates via mk-codec 0.5: template-id stub check at (0,0);
  set-aside plates; the fingerprint step; the 33-byte canonical order;
  the wrong-network set-aside message; typed → stored `@j` translation
  and the role table. Seating keeps each seat's **full** xpub as the seed
  or plate gives it (depth, parent fingerprint, child number) and its
  master fingerprint (the seed's, or the plate's origin fingerprint),
  which M11 hands to `bip388_policy` as a `Seat` (§13 I1, r2 I-1).
- Seating precedence (a0) a seat the card's **Pubkeys TLV** keys (filled
  from the card in every verb; a plate or seed for it must give the same
  33-byte key and chain code, else refused, or set aside with a warning
  in `export` mode; a keyed seat still needs its fingerprint on a card
  with fingerprints; every `@N` filled before md-codec derives), then
  (a) plate, (d) hot seat, (b) Fingerprints TLV card, (c) no
  Fingerprints TLV, (e) fingerprint-matched wrong letter;
  shared-letter enumeration counts; confirmation rules (the Pubkeys TLV
  confirms a keyed seat); `--try-seatings [K]` bound K! (K = 4 by
  default, raisable), covering letter-collision and seed/plate
  disagreement seatings. RED: the spec's keyed-card vector family at
  the library level.
- Kits by role, using M9's open test for the heir refusal. **C1 extra
  plates:** minted whenever the creator lists every seed; one per seat,
  the hot seat included; stored with the next different seed in seat
  order, the hot seat's seed counting as its parent's (the one-seed
  case too); the label carries the set id; the "<n> kit mk1 plates + <m>
  extra plates" total; the creator kit note, with one line per seed
  naming each of its seats' places, and the per-row hand-out consents
  (`--lockup-slot`, `--lockup-no-window`, `--reorder-slot`). **No extra
  plate for a seat the card's Pubkeys TLV keys**: a fully keyed card
  prints "this card carries every xpub: no extra plate", a partially
  keyed one mints extras for its unkeyed seats only. RED: `creator:A,B,H`
  (three extras), the creator-only 2-of-3, owner-heir `creator:A,H` (two
  extras), the keyed-`@0` 2-of-3 (two extras), and a golden row per
  print.
- **At `5a12acd` (for M10b):** no new M10b row. `m10b_hoton_letter_not_free_refused`'s text now names what takes the letter ("<seat @j's | lettered entry <entry>'s>") and loses the parent's-letter alternative (r38 N-4). Every spec vector with `--hot-child` now carries `--first-hot-child <parent>` (r41 M-4, r42 M-4): M10b's mandatory history input makes the M10a vectors' CLI forms pass it.
- **At `90ce628` (for M10b):** no new M10b row and no note; M10b starts after RC, from code that matches `90ce628`.

#### M10b build status (2026-09-29, branch `m10b-floor`, base `f3ad978`)

Built, TDD, library only (`history.rs`; `hot.rs` searches above the
floor). Spec `9c0dc44` (identical at origin/master `eb61c16`), md-codec
`6cf6599` (md-codec-v0.48.4), miniscript `ff4732e`: all as D2 and RC.
nextest is absent on the build box, so each gate ran `cargo test
--locked --workspace` once, captured to a file; rows ran by exact name
(`-- --exact`).

- **Stage A** (floor, history floor, mandatory history input, parent
  confirmation, prints): `606e4da` RED (15 rows, all failed), `3ee0dec`
  GREEN. Tests: 766 passed.
- **Stage B** (`--hot-on`, cross-card hot/cold guardrail, invariant):
  `32d4bf4` RED (18 rows; 17 failed, `m10b_floor_invariant_at_or_above`
  passed at RED since stage A already held it for the search), `42808b7`
  GREEN. Tests: 784 passed.
- **Stage C** (creator kit notes, COMPROMISED label, the eight spec
  history vectors): `5c2f189` RED (15 rows, all failed), `667c513`
  GREEN, `406e099` vectors, `b65d106` rustdoc escapes. The five M10a
  hot-child vectors gain `first_hot_child` (additions only):
  `m10a_hot_vec_r20i1_index_search`, `m10a_guard_vec_hot_child_in_2of3`,
  `m10a_hot_vec_no_cold_owner_key`,
  `m10a_kit_vec_heir_lists_hot_parent_refused`,
  `m10a_kit_vec_r21i3_hot_kit`. Eight `m10b_` vectors added; the
  manifest gained eight entries. No other vector moved.
- **Close.** 48 of 48 TRACE rows matched by exact name, 48 ok. Tests:
  800 passed, 0 failed, 2 ignored (751 + 48 rows + `m10b_corpus_committed`).
  doc, fmt, clippy `-D warnings`, the rustdoc job and vendor-freshness
  all OK.
- **Readings:** errata E44 (FOLLOWUPS `mr-spec-errata-e44`); no
  plan/spec disagreement. **Open for M13a:** FOLLOWUPS
  `mr-m13a-history-wiring` (flags, device name, `history_notes`, the
  other hot-child vectors' CLI forms).
- **Whole-diff review** (`agent-reports/whole-diff-mr-M10b.md`, AMBER
  0C/1I/2M/2N), folded: report `e10bfd0`, RED `f27e01c`, GREEN
  `2a79c4f`, docs.
  - I-1: the reverse cross-card guard derives this card's seeds at a
    TLV-less given card's hot-seat path and compares with its
    `--sibling-keys` xpub. That is the reviewer's fix 1, with seeds
    passed by stored seat. Fix 2 would need a fingerprint `--sibling-keys`
    do not carry, and it would be unverified. One row added:
    `m10b_hotcold_reverse_sibling_keys_refused`.
  - m-1: the `--hot-on` hint is skipped at a history floor split across
    lengths.
  - m-2, n-1, n-2: docs.
  - At close: 49 of 49 rows by exact name; 801 passed, 0 failed, 2
    ignored; every gate OK; no vector drift.

### RA — re-anchor the merged code to spec `5a12acd` (§5, §5a, §5c, §6, §7, §9 Q11)

**Why a phase.** P0 and M1-M10a were built against `a3897e5`. The spec
then folded the build's errata E1-E28 and the Q25 ruling (`eb21af5`),
the r35-r38 reviews and the stress-2 minors, and the owner ruling
"Require a flag" (`5a12acd`, PR 4, merged at `6901ff0`). Most of that
states what the build already does, but some of it changes merged
behaviour, and the merged phases gain 72 rows (68 new, 1 for stage E,
3 whose tests exist). RA does that work before M10b, so every later phase starts from
code that matches its spec. TRACE marks the rows ("How to read":
**RA (behaviour changes)**, *RA confirm*, and the table "Added by the RA
re-anchor"). R0 r1 (`agent-reports/R0-mr-RA-r1.md`, NOT GREEN) is
folded here; the fold map is §14.

**Status (build, 2026-09-29, branch `ra-impl`, base `1b1e03b`):**
stages A-D built (A `8833ff2`/`1150a05`/`8479914`; B
`c2f5c85`/`cb0d178`/`3809d6e`; C `358ed57`/`f4334fc`/`cf21720`, with
`de0002e`, `060cdc9`; D `1fc43df`/`707abdb`/`ce694d8`); rows by exact
name A 30/30, B 32/32, C 15/15, D 36/36, and **all 114 names 114/114**;
full run at D 694 passed, 0 failed, 2 ignored; doc tests, fmt, clippy
and vendor-freshness clean at each stage; nextest is not installed on
the build box, so `cargo test --locked --workspace` stood in. Stage E
closed without code by the owner's E32 ruling "refuse" (2026-09-29).
Merged into the build branch at `c0c0eea`; the whole-diff review
(`agent-reports/whole-diff-mr-RA.md`) is GREEN with 6 minor and 5 nit
findings, folded into phase RB (§15). Departures and
defects (TRACE "RA build", errata E35-E36): (1) the heir and hot/cold
vectors at tip time 1,787,000,000 cannot have their time `after()`
"already past" in a run (E36): the library vectors use a zero lead in
seconds and Δ_time 87,000,000 s; (2) stage C's `andor` Z vector follows
§5a's removal rule, not L3286/L3191's text (E36); (3) rows outside a
stage's list changed under their names (TRACE "RA build" lists them),
among them the *RA confirm* row `m9_guard_exact_integer`; (4) stage D
changed six M10a kit vectors besides r21 I3 (the every-kit notes), where
this plan expected hot-path and hot/cold print changes, and none of
those moved; kit vectors are now tagged Q35; (5) "each seat's kind" is
passed as supplied or card-only (E35); (6)
`m4_hdr_vec_bundle_refusals_keep_reason`'s Rule says the self-reference
and two-seats vectors keep their reason when out of order, which E30's
default does not give (they refuse at the order check); the vectors the
spec lists are in order, so the row passes.

**Inputs.** Spec `5a12acd`. Baseline unchanged: md-codec tag
`md-codec-v0.48.4` (`6cf6599`), rust-miniscript `ff4732e`, ms-codec
0.9, mk-codec 0.5. `mr-codec` only: RA touches no CLI (there is none
yet) and no dependency, so `vendor/` does not change.

**Rows.** 114 names: the 68 new rows of M3-M10a (M3 9, M4 6, M5 4, M6 5,
M7 1, M8 1, M9 16, M10a 26), the 16 rows marked RA (behaviour changes),
and 30 *RA confirm* rows (27 marked in the main table, and the three M9
`thresh` costing rows of the added table, whose tests exist). The
phase-close commit runs each by exact name (`-E 'test(/(^|::)<row>$/)'`) and
quotes the count against 114; the 16 changed rows keep their names and
change their assertions. Every earlier row must still pass: the full
`cargo nextest run --locked` count is quoted too. One marked row,
`m3_lexer_repeated_placeholder_refused`, is **held** (stage E): it is
not changed, so it counts as passing under its old assertion, and the
phase-close note says that it passes against a rule the spec no longer
states (errata E32, a build limitation).

**Order.** One implementer, one worktree (`ra-reanchor` or a branch
from it, never under `/tmp`). Stages A-D, each a RED commit (the stage's
new rows and changed assertions, failing) then a GREEN commit. A, B and
C are independent; D needs C (the policy vectors and `Bip388Policy`'s
per-seat record) and touches the hot/cold guard through `opens_soon`.
**Every stage's GREEN commit runs the corpus drift gates of every merged
phase (M3-M10a)**, not only its own: stage A's header change and stage
B's guard change can reach M10a's corpora. Stage E waits (below).

#### Stage A — header, rows, payload, chunks, identity (M4-M8)

- **RED rows (17 new):** `m4_hdr_vec_u_raw_16_0_17`,
  `m4_hdr_rules_in_field_order`, `m4_hdr_bundle_entries_ascending_refused`,
  `m4_hdr_bundle_entries_written_sorted`,
  `m4_hdr_vec_bundle_refusals_keep_reason`,
  `m4_hdr_varint_equals_write_varint`,
  `m5_row_arg_varint_equals_write_varint`,
  `m5_row_preset_id_unassigned_refused`, `m5_row_mask_layout`,
  `m5_row_none_s_ne_1_at_preset_id`,
  `m6_pay_vec_pkh_shwpkh_bip44_49_vs_pr`,
  `m6_pay_vec_md1_version12_refused`, `m6_pay_md1_card_form`,
  `m6_pay_vec_f217_md1_chunked`, `m6_pay_legacy_check_admitted` (the
  test exists; it becomes a row), `m7_id_setid_preimage_no_pad`,
  `m8_chunk_count_canonical_refused`. **Changed (1):**
  `m6_pay_unknown_md1_version_refused`. Its RED is observable although
  md-codec 0.48.4 already refuses version 12: the test calls a new
  `card::md1_version(&BitRun) -> Result<u8, Error>`, which does not
  exist yet, over all 16 values. **Confirm (12):** `m4_hdr_u_field`,
  `m4_hdr_bundle_repeat_refused`, `m4_hdr_nonminimal_varint_refused`,
  `m5_row_scriptless_s1_only`, `m5_row_no_spending_path_refused`,
  `m5_row_rows_form_s1_refused`, `m5_row_vec_sizes`,
  `m6_pay_bundle_child_two_seats_refused`, `m6_pay_vec_valid16_refused`,
  `m6_pay_distinct_origin_paths`, `m6_pay_vec_refusal_order`,
  `m7_id_bundle_self_ref_refused`.
- **Code.** `header.rs`: the writer sorts the bundle list by each
  entry's encoded bits (MSB-first); the reader refuses a list not in
  strictly ascending order once every entry is read and the per-entry
  checks have run (count, kind 3, repeat, two child entries, child
  letter = parent's), before the rounds field (errata E30: the own-set-id
  rule and the child-letter-on-two-seats rule stay where §4's decode
  order puts them, step (3)); a new error `BundleOrder` with its
  refusal vector. `layout.rs`: `PROVISIONAL_U_ENCODING` becomes a
  normative constant (U as its value) outside the provisional set; the
  header vectors stay Q1-tagged for the version field. `card.rs`:
  `md1_version` reads the carried md1 header's 4-bit version itself and
  refuses any value but 4 and 8 (`UnknownMd1Version`); decode calls it
  before md-codec sees the bits. `chunked.rs`: refuse a set whose count
  is not `chunk_count_min(len)` (`ChunkSizes`).
- **Tests the sort breaks.** `tests/m4_props.rs` (`fix_bundle`) and
  `tests/m7_props.rs` generate unsorted bundle lists for their
  round-trips: the generators sort their lists (the round-trip then
  compares equal lists), so a property run never meets the order refusal
  by accident. The order-refusal vector cannot come from the sorting
  writer: the test builds it with a raw writer in the test support that
  swaps two entries' bit ranges of a sorted encoding, and asserts
  `BundleOrder`.
- **Vectors.** `m4_hdr_vec_bundle_two_cards_lettered` and
  `m4_hdr_vec_bundle_two_cards_hot` list the kind-0 entries `3f2a9c41`
  then `01234567`, which the order rule now refuses: rewrite them in
  ascending order (their bytes change; name each in the commit). Every
  other committed vector with two or more entries (the RA commit lists
  them; `m7_id_vec_setid_excludes_fields`, `m4_hdr_vec_all_fields`,
  `m4_hdr_vec_bundle_one_card_*` are ascending by kind) and every
  bundle refusal vector is re-checked: each still refuses for its own
  reason (`m4_hdr_vec_bundle_refusals_keep_reason`). New: the U = 16/0/17
  vectors, the order refusal, the version-12 refusal, the `pkh(@0)` and
  `sh(wpkh(@0))` convention cards (Q35), the over-80-symbol F-217 md1
  card, a non-canonical chunk count (Q11). No M8 vector should change
  (the writer already uses the minimum count); the drift gate proves it.

#### Stage B — guardrails (M9)

- **RED rows (16 new):** `m9_guard_region_rule`,
  `m9_guard_vec_r36_reorder_centroid`, `m9_guard_vec_open_interior_rho`,
  `m9_guard_vec_open_one_rho_not_open`, `m9_guard_vec_open_block_cancel`,
  `m9_guard_tip_lead_overflow` (the test exists), the eight
  `m9_*_readings_*` rows (E26's readings, now spec text: assert each
  reading the bullet names, reusing the M9 helpers), `m9_tip_time_u32`,
  `m9_guard_tip_post2038_time_slot`. **Changed (3):**
  `m9_guard_rates_open`, `m9_guard_open_definition`,
  `m9_guard_ownwallet_exact_decision`. **Confirm (13):**
  `m9_guard_opening_time`, `m9_guard_rates_reorder`,
  `m9_guard_rates_far_lock`, `m9_guard_exact_integer`,
  `m9_guard_reorder_exact`, `m9_guard_far_lock_shift`,
  `m9_guard_delta_duration`, `m9_cost_weight_selfcheck`,
  `m9_cost_vec_tiers`, `m9_guard_template_short_older` (adds the
  `older(2016)` no-warning / `older(2015)` warning tie: "under" is
  strict, errata E31), and the added `m9_cost_thresh_subsets`,
  `m9_cost_thresh_backstop`, `m9_cost_thresh_unsignable_subset`.
- **Code.** `guard.rs`: the time-axis threshold becomes 2016 · ρ, a
  piece affine in ρ (the within bound `t + 2016ρ`, and in the "earlier
  by more than the threshold" clause `m_i + 2016ρ < s_j`, in place of the
  constant offset 2016 · 660 s), in every place the constant lives:
  `open_regions`, which also makes the member's "within" closed (`le`)
  and slot 0's "not within" strict (`lt`), as the region rule lists
  them; `early_lines` (the consented hand-out print), which builds its
  own member `within` with `lt` and must become closed at t + 2016ρ; and
  `window_end(&all, thr)`, whose constant `thr` must bound with
  2016 · 660 s (the largest threshold over the range); and any other
  caller of `threshold(Axis::Time)` on a two-sided test.
  `template_short_older_warning` does not change (one-sided, 660 s,
  strict, as the spec's "under"). The `delta_duration` doc comment's
  stale example (`guard.rs` "1 epoch ≈ 114 days") becomes the spec's
  "1 epoch ≈ 102 days" for 16,384 blocks at 9 minutes (§6; 114 days is
  §4's figure at 10 minutes).
  The region decision itself (`paths::span`) stays: it refuses a region
  only when one strict line holds every vertex of its closure, which is
  exact and equals the spec's vertex-plus-centroid rule (a 2-D closure's
  interior, or a segment's relative interior, is in R unless a strict
  line contains the whole closure); `m9_guard_region_rule` asserts both
  deciders agree on the r36 and r37 regions and on random regions.
- **Vectors.** The four new vectors are all **vectors of the decision
  function**, as the spec gives the r36 one: the pieces (the member's and
  slot 0's locks, the range) are given directly, not produced from a
  card and row. `m9_guard_vec_open_interior_rho` gives the member time
  lock 1,150,000 s and slot 0's 1,250,000 s after the deposit;
  `m9_guard_vec_open_one_rho_not_open` gives slot 0's deadline at
  1,200,000 s moved to 1,250,000 s; `m9_guard_vec_open_block_cancel` is
  the spec's `and_v(v:pk(@1),and_v(v:after(1700000000),older(2100)))`
  with `set-wait:2400`, which is card-level. The r36 decision vector
  gives the range directly and its "deposit before" bound is T + 60,006.
  Then regenerate the M9 corpus: `m9_corpus_committed` shows every
  changed file, and each is named in the GREEN commit with the reason
  (expected: none on the height axis unless a vector sits at a
  2,016-block tie, since the member's "within" becomes closed and slot
  0's "not within" strict on the height axis too; time-axis open
  verdicts near 12.6-15.4 days may move).

#### Stage C — evaluator and BIP 388 policy (M3)

- **RED rows (9 new):** `m3_eval_noop_ops_accepted`,
  `m3_eval_vec_epoch21_member_invalid`,
  `m3_walk_vec_remove_andor_z_in_or_d_x` (the spec's shape, beside the
  build's `or_i` one), `m3_eval_andor_y_descends`,
  `m3_render_seat_check`, `m3_render_seat_check_vec_bip32_tv1`,
  `m3_render_policy_registrable_one_seeded_seat`,
  `m3_render_policy_card_only_foreign_key`,
  `m3_render_policy_dropped_seat_not_counted`. **Changed (3):**
  `m3_render_policy_card_only_not_registrable`,
  `m3_render_policy_registration_accessor`,
  `m3_render_policy_no_fingerprint_card`. **Confirm (3):**
  `m3_eval_step3_clamp`, `m3_render_policy_seated_xpubs_exact`,
  `m3_eval_vec_index_limit` (adds the S = 3 assertion: member
  (89,478,485, 0) does not exist although its chains fit).
- **Code.** `render.rs`: `seat_check(chain_code, key) -> String`
  (SHA-256 over `b"mr1/sc"` ‖ chain code ‖ key, first 10 bytes, lower
  hex, `sc:` and five dash-separated groups of four). `bip388_policy`
  already takes the network and `CardKey::key_info` already uses
  `--network`'s version bytes with parent fingerprint 0; a card-only seat
  becomes a foreign key by setting **depth and child number to 0**
  (today: depth = the origin's length, child = its last component), with
  origin `[fp/path]` when the card has fingerprints, else none.
  `Bip388Policy` records per seat whether it is seeded/plated, card-only
  or dropped, its xpub text and seat check, and the dropped seat
  indices; `render` has no seat map, so it formats no letter (the
  "seat <i> (letter <L>): not in this member" text is `Seating`'s, stage
  D). A seat given a seed or plate whose master fingerprint is unknown
  (`Seat::master_fingerprint` None, a plate with no fingerprint on a
  `--no-fingerprints` card) is carried with no origin and **does not
  count** toward registrability (errata E34), as today's exactness rule
  already treats it; `m3_render_policy_no_fingerprint_card` asserts the
  case. `for_registration` refuses only when no carried seat counts
  (`NotRegistrable`, naming the dropped seat indices that were seeded or
  plated), and keeps `NotRegistrableFingerprint` for a disputed seat
  (E29 §3) ahead of that rule. The seated-seat checks (key, chain code,
  network, depth, child, master form, fingerprint = card's) are
  unchanged.
- **Vectors.** The TV1 seat check `sc:d3f5-7d6c-628c-99c4-1d6c` with
  negative asserts for `547d2aa2…` (key first) and `61d908f6…`
  (untagged), recomputed by this step (§14); every M3 policy vector
  whose card-only key text changes (depth and child from the origin →
  0/0; the version bytes do not change) is named in the commit.

#### Stage D — hot seat and kits (M10a)

- **RED rows (26 new):** `m10a_kit_vec_heir_older2400_passes`,
  `m10a_kit_vec_heir_older2000_refused`,
  `m10a_kit_hot_rerun_every_seat_first`, `m10a_kit_hot_rerun_refused`,
  `m10a_kit_hot_rerun_scope`, `m10a_kit_hot_rerun_flag_admits`,
  `m10a_kit_hot_rerun_slot0_only`, `m10a_kit_hot_rerun_eq_slot0_warning`,
  `m10a_kitnote_hot_empty_list_form`, `m10a_kitnote_hot_upgrade_00_today`,
  `m10a_kitnote_hot_no_hot_form`, `m10a_kit_vec_hot_branch_after1300000`,
  `m10a_kit_vec_owner_heir_hot_every_seat`, `m10a_kit_vec_or_i_older5000`,
  `m10a_kitnote_heir_no_hot_suggestion`,
  `m10a_kitnote_cheap_wallet_no_hot_form`, `m10a_kitnote_privacy_line`,
  `m10a_kitnote_seat_origin_paths`, `m10a_kitnote_read_by_mr`,
  `m10a_kitnote_parent_plate_spends_hot`,
  `m10a_hotchild_sibling_letters_not_taken`,
  `m10a_seat_policy_vec_fully_keyed_2of3`,
  `m10a_seat_policy_vec_signet_tpub`,
  `m10a_seat_policy_vec_dropped_seat_refused`,
  `m10a_hotcold_vec_time_older2400_passes`,
  `m10a_hotcold_vec_time_older2016_tie_passes`. **Changed (8):**
  `m10a_kit_heir_spends_today_refused`,
  `m10a_kit_heir_spends_today_other_rows_note`,
  `m10a_kitnote_heir_spends_today`, `m10a_hot_open_slot_warn`,
  `m10a_kitnote_hot_spends_today`, `m10a_kit_vec_r21i3_hot_kit`,
  `m10a_kitnote_cheap_wallet_not_restorable`,
  `m10a_hotcold_one_template_test`. **Confirm (2):**
  `m10a_seat_for_spend_fingerprint_differs_display_only`,
  `m10a_seat_render_seats_carry_dispute` (both beside stage C's changed
  `for_registration`: a disputed seat stays display-only).
- **Code.** `hot.rs`: `opens_soon` converts the path at 660 s (the
  threshold's own rate) and prints "after N days" at 540 s per block,
  rounded down, a time `older` from its seconds, with a delay under one
  day printed as "after N hours" and under one hour as "after less than
  1 hour" (errata E33; E29 §2 superseded). It takes the tie from its
  caller: **closed** ("within", errata E31) for the heir test, the
  hot-path warning (`hot.rs:648`) and `spend_slots` (`kits.rs:729`),
  **strict** ("under", as the spec says) for `hot_cold_guard`
  (`hot.rs:593`), whose `HotColdSeed` text changes with the print rule.
  `kits.rs`: the heir test takes `hot` aside; for a role listing `hot`,
  the every-seat rule first, then the rerun with the hot seat held,
  deciding only where the test without `hot` passes at the same epoch,
  in **`create` mode only** (the `upgrade`-mode rerun, at epoch 0 and
  at the first receivable epoch, is M13b's, with its two rows); a new input `heir_holds_hot_path: bool` admits
  every role the rerun refuses (the kits build; the report of which
  roles it admitted, and "admitted none", is M13a's library half, with
  its print rows). Kit notes: the three hot-child forms (slot list;
  empty list with "after N days | from <date>", the two parentheticals,
  M in hours under a day, a time lock's own date; `upgrade`'s "(0, 0)
  today" lead, decided by the builder's existing `upgrade` mode; the
  no-`--hot` form first), the heir cheap-wallet note without the "or
  list the hot child" clause where the rerun fires or `hot` would hold
  every seat, the no-`--hot` cheap-wallet form, and in every kit the
  privacy line, each seat's origin path (Q35: `Pr` from `layout`) and
  the "read by `mr`" line; the parent-plate line in each kit that holds
  a hot child's parent. `bip85`/`hot`: a `--bundle-card`/`--sibling`
  card's seat letters do not make a letter not free. `seating.rs`:
  `Seating::bip388_policy` already passes the network; it passes each
  seat's kind (seeded, plated, card-only) to stage C's policy and
  formats "seat <i> (letter <L>): not in this member" from
  `Bip388Policy`'s dropped seats and its seat map.
- **Vectors.** The r21 I3 kit vector changes (no `hot` suggestion; a
  refusal without the flag; the kit with it); the heir `older(2400)`/
  `older(2000)` pair at tip time 1,787,000,000; the three-seat
  `after(1300000)`, the `owner-heir --hot @0` and the `or_i`
  `older(5000)` vectors; the three library policy vectors; the two
  hot/cold vectors (the time-axis `older(2400)`, refused by the build
  and passing now; the `older(2016)` tie passing, `older(2015)`
  refused, and the height-axis `older(2016)` passing as before). The
  spec's hot-child vectors now carry `--first-hot-child`; M10a's search
  runs with an empty history, which gives the same child, so those
  library vectors do not change (M13a passes the flag). Every other
  changed M10a vector (hot-path and hot/cold "after N days" texts at
  540 s, rounded down, hours under a day) is named in the GREEN commit.

#### Stage E — held: a repeated placeholder (errata E32, a build limitation)

**Decided (owner, 2026-09-29): "refuse".** Stage E takes the retire path
below: no code changes; `m3_lexer_repeated_placeholder_refused` passes
against the ruling, `m3_lexer_repeated_placeholder_one_index` is
retired, and M13a writes `m13a_create_repeated_placeholder_refused`
(formerly `…_warn`). The spec's §7 presets must say so (E32).

The spec has `create` warn on a template in which one `@i` occurs more
than once, and not refuse (§7 presets, stress-2 PROTOCOL PM-3; refusing
is *open* for the owner). The spec's model already determines the
carriage: BIP 388 placeholders are indices, md1's `n` counts distinct
`@i`, and md-codec admits a repeated index (`validate.rs` orders first
occurrences only). The blocker is the build's own D4 text route: the
merged lexer refuses it (`m3_lexer_repeated_placeholder_refused`),
because md-codec's text route would split it into two placeholders. So
this is a build limitation, and the plan is the defect. It stays held
only on the owner's open choice (FOLLOWUPS `mr-e32-repeated-placeholder`),
with a deadline: **stage E lands before M13a is dispatched**. If the
owner has chosen "refuse" by then, the lexer stays and the spec is
folded to match; otherwise stage E implements the spec text: the lexer
maps repeated occurrences to one index, the md1 tree is built directly
with that index repeated (not through the text route), the row's
assertion flips to admit, and `m13a_create_repeated_placeholder_warn`
prints the warning. Until then RA's close note records that
`m3_lexer_repeated_placeholder_refused` passes against a rule the spec
no longer states.

Stage E follows the RA stage pattern, in the RA worktree or a branch
from the merged RA:

- **RED:** flip `m3_lexer_repeated_placeholder_refused` to assert the
  template is admitted (the name stays; the row's rule changes), and add
  `m3_lexer_repeated_placeholder_one_index` (a repeated `@i` is one
  placeholder: one index, one seat, one seat-map letter, counted once in
  m, the md1 tree carrying the index at each occurrence; the card
  round-trips, `tr()` only).
- **GREEN:** the lexer and the direct md1-tree builder; the M3 corpus
  drift gate (and every merged phase's, as at each stage); the §6 gates;
  the two rows by exact name.
- **Review:** a whole-diff review of stage E appended to
  `agent-reports/whole-diff-mr-RA.md` (or its own
  `whole-diff-mr-RA-E.md` when RA has already closed).
- If the owner chooses "refuse" instead, neither row changes; the spec
  fold is recorded in E32, and `m3_lexer_repeated_placeholder_one_index`
  is marked retired.

#### Close

- The plan §6 gates: `cargo nextest run --locked`, or `cargo test
  --locked --workspace` where nextest is absent (full count quoted; the
  RA build ran the latter, RA whole-diff m-6), `cargo test --locked --doc`, `cargo fmt --check`, `cargo clippy
  --locked --all-targets -- -D warnings`, `bash
  ci/repro/vendor-freshness.sh`, the 114 names by exact name, and the
  corpus drift gates of every merged phase (M3-M10a), as at every stage
  GREEN.
- A mandatory whole-diff review (`agent-reports/whole-diff-mr-RA.md`)
  over the whole RA diff.
- Errata: E29 §2's hot-path reading is superseded (the GREEN commit
  updates E29); E30, E31, E33 and E34 stay open for the spec thread with
  their defaults; E32 is decided "refuse" (owner, 2026-09-29), for the
  spec's §7 presets to say; E35-E36 are the build's.

### RB — re-anchor the merged code to spec `e69c7f1` (§2, §3 *Chunked form*, §4, §5c, §6, §7, §9 Q1, Q11)

**Why a phase.** RA brought P0 and M1-M10a to `5a12acd`. The spec then
merged PR 5 at `eef1a62`: the build errata E29-E34 fold (`d3e0b8c`), r43
with the owner's E32 ruling "refuse" (`2da5b8a`), r44's counting reading
for key-set tests (`129185c`), r45's one quorum definition, linear test
and hash fragments (`0329b71`) and r46's minors (`e337b24`). Then spec
PR 6, whose head is **`e69c7f1`** (reviewed through r49, 0 Critical and
0 Important; merged on master at `5adba54`), folded the owner's Q11
ruling (2026-09-29 05:11, "Take it"; rationale
`agent-reports/Q11-fable-recommendation.md`) with r47-r49: §3 gains
*Chunked form*, §4 a decode step (0), and its status entry lists build
impacts (1)-(9). And the RA whole-diff review
(`agent-reports/whole-diff-mr-RA.md`, GREEN, 0C/0I/6m/5n) left two real
fixes (m-1, m-2) and four test or text fixes for the next re-anchor. RB
does all of it before M10b, so M10b and the CLI phases start from code
that matches `e69c7f1`. TRACE marks the rows ("How to read": **RB
(behaviour changes)**, *RB confirm*, **RETIRED at `e69c7f1`**, and the
table "Added by the RB re-anchor"); its "Re-anchor log (`5a12acd` →
`e69c7f1`)" and plan §15 record the trace.

**Inputs.** Spec **`e69c7f1`, spec PR 6's head** (branch
`claude/project-thread-4lxmv5`), taken from the build branch: the RB
worktree merged `claude/project-thread-o0042a` at `370b2c6` (master's
PR 6 merge `5adba54` inside) as `5f05659`, and its spec file is
byte-identical to `git show e69c7f1`. The same merge brings the rustdoc
fixes `c66c037` and `d3ed896` (two `invalid-html-tag` errors in private
docs of `seating.rs` and `kits.rs`). The Q11 ruling as folded: the
build's layout (2-bit preset id, row mask unit 0 first with each
argument after its opcode, the 37-bit chunk header, chunks of at most
45 bytes, 2 to 64, count = max(2, ⌈len / 45⌉), the split formula) is
ruled, except that the **chunk version is 15** (`1111`) and **card
version 7** is reserved, never written and refused on a single string;
every chunk begins `mr1l`. Its one sub-item, the capacity refusal also
naming `--no-fingerprints` (M13a, M13b), was a *default* and is now
ruled by the owner as built ("Also suggest it", 2026-09-29 05:37): no
row carries a Q11 gate. Baseline
unchanged: md-codec tag `md-codec-v0.48.4` (`6cf6599`), rust-miniscript
`ff4732e`, ms-codec 0.9, mk-codec 0.5. `mr-codec` only; no dependency
changes, so `vendor/` does not change.

**Rows.** 115 names (after the R0 r1 fold, §15): the 37 new rows of
M3-M10a in TRACE's RB table (M3 4, M4 2, M6 2, M8 11, M9 10, M10a 8), the
21 rows marked **RB (behaviour changes)**, and 57 *RB confirm* rows (48
in the main table, 9 in the RB table). Each runs by exact name (`-E
'test(/(^|::)<row>$/)'`) and the phase-close commit quotes the count against
115. The 21 changed rows keep their names and change their assertions. Three rows are
**retired** (`m10a_signer_paths_thresh_multi_split`,
`m10a_signer_paths_work_bound`,
`m10a_hotcold_vec_time_older2016_tie_passes`): RB deletes their tests
and vectors, and the close quotes 0 matched for each by exact name.
Every other earlier row must still pass (full count quoted).

**Order.** One implementer, one worktree (never under `/tmp`). Stages
A-D, each a RED commit (the stage's new rows and changed assertions,
failing), a GREEN commit and a vectors commit. A (M3) comes first,
because B's decode rule reuses A's lexer text and D's texts use A's
policy record. B and C are independent of each other. D needs A (the
registrability texts), B (nothing but the corpus) and C (the counting
reading, which D's key-set tests call). Every stage's GREEN commit runs
the corpus drift gates of every merged phase (M3-M10a). **A RED row that
passes at once** (a rule the build already has that this plan did not
spot) moves to Confirm in the stage's commit message and TRACE, and **a
Confirm row that fails** under the stage's change moves to Changed the
same way (R0 r1 I-1); the count stays 115. Tests outside TRACE that
assert a moved refusal are updated in the same stage and named in its
commit message.

#### Stage A — lexer, hash fragments, BIP 388 texts (M3)

- **RED rows (4 new):** `m3_lexer_repeated_placeholder_text_wsh_tr`,
  `m3_lexer_hash_fragment_refused`, `m3_render_policy_disputed_text`,
  `m3_render_policy_no_fp_seat_text`.
- **Changed (3):** `m3_lexer_repeated_placeholder_refused` (Kind P → D:
  the lexer refuses before any miniscript parse, in `wsh()` and `tr()`,
  with §4's pinned text "placeholder @i occurs <n> times: no BIP 388
  signer can register this set's members; give each occurrence its own
  seat (two seats of one seed are two keys under the path convention,
  §3)", where the build prints "@i appears more than once in the
  template: …" (`error.rs`); the error is reused by decode, stage B),
  `m3_render_policy_no_fingerprint_card` and
  `m3_render_policy_registration_accessor` (E34 folded with its texts:
  "seat <i>: plate k carries no master fingerprint: a signer holding it
  cannot register this policy; give its seed" in the note and the
  refusal, and a fingerprint-disputed seat makes the **whole** policy
  display-only: "seat s is fingerprint-disputed: the policy is offered
  for display only").
- **Confirm (2):** `m3_render_invalid_member_refused`,
  `m3_render_invalid_member_time_form` (`after(<out of range: time N>)`,
  already built; RB adds the time case).
- **Code:** `template.rs` lexer (repeated-placeholder text; a
  hash-fragment scan of the template route: `sha256`, `hash256`,
  `ripemd160`, `hash160`, refused with no override, "this template has a
  hash fragment (<fragment>): hashlocks are deferred in this release");
  `render.rs` `SeatSource` tells seeded from plated (RA whole-diff n-3,
  since the text now says "plate k") and carries the plate index;
  `for_registration`'s disputed and no-fingerprint refusals.

#### Stage B — the Q11 ruling and chunked form, decode rules (M1, M4, M5, M6, M8)

- **RED rows (15 new):** `m4_hdr_version_all_ones_reserved` (Q1),
  `m4_hdr_vec_version7_single_refused` (Q1),
  `m6_pay_repeated_placeholder_refused`, `m6_pay_hash_fragment_warn`,
  `m8_chunk_vec_first_symbol_l`, `m8_chunk_decode_step0_order`,
  `m8_chunk_too_short_refused`, `m8_chunk_set_rule_order`,
  `m8_chunk_set_refusal_names`, `m8_chunk_vec_version0_refused`,
  `m8_chunk_vec_flag_clear_v15_refused`,
  `m8_chunk_vec_reassembled_version7_unknown` (Q1), and, checked first
  (the build's `parse_chunk` may already refuse them), the three
  symbol-pad vectors `m8_chunk_vec_pad_extra_symbol_refused`,
  `m8_chunk_vec_pad34_extra_byte_refused`,
  `m8_chunk_vec_pad_nonzero_bit_refused`.
- **Changed (5):** `m8_chunk_split_reassemble` (R0 r1 I-1: `big +
  big[1]` is refused `ChunkDuplicate(1)`, not `ChunkTooMany`; its
  odd-slicing set is rebuilt at version 15), `m8_chunk_repair_index_gap`
  (I-1: the lowest missing index only), `m1_corpus_provisional_gate` (every layout Q11 tag
  goes; a Q11 tag is left only for the open `--no-fingerprints` lever
  sub-item's M13 vectors; "final" still needs no Q1 or Q11 tag),
  `m8_chunk_header_layout` (chunk version 15; any other refused as
  `ChunkVersion`, so a version-0 chunk is refused; I-1: its
  `too_short`, `count_one` and `index_out_of_range` vectors change, see
  Vectors),
  `m8_chunk_vec_chunked_card` (its chunk strings change; content, set id
  and digest do not).
- **Confirm (11):** `m4_hdr_bundle_entries_ascending_refused` (E30
  folded), `m4_hdr_vec_bundle_refusals_keep_reason` (Rule reworded per
  RA whole-diff m-4; its `vec![card_entry(9), child_entry(0, true, 1, 0,
  3, 0)]` case, which is in order, swapped to `vec![child_entry(0, true,
  1, 0, 3, 0), card_entry(9)]` with the same `BundleChildLetterIsParent(0)`
  expectation, m-5), `m5_row_preset_id_unassigned_refused`,
  `m5_row_mask_layout`, `m6_pay_vec_refusal_order`, `m8_chunk_pad_le7`,
  `m8_chunk_count_canonical_refused`,
  `m8_chunk_vec_digest_single_eq_chunked`, `m8_chunk_symbol_pad_refused`,
  `m8_chunk_form_by_string_count`, `m8_chunk_two_chunk_framing_admitted`.
- **Code (PR 6 build items (1)-(9), one to one; R0 r1 n-3):**
  (1) `layout.rs`: `PROVISIONAL_CHUNK_VERSION = 0` becomes a ruled
  `CHUNK_VERSION = 15`, written by `ChunkHeader::write` and required by
  `ChunkHeader::read`.
  (2) Card version 7: the reserved set is **derived from
  `PROVISIONAL_VERSION_BITS`** (the all-ones value at width 3), with a
  test that width 3 reserves exactly {7}, so a Q1 width change fails
  loudly (§9 Q1 leaves the wider rule open, r47 m6; R0 r1 m-7). The
  header writer never emits it. The header reader, given
  `PayloadForm::Single`, refuses version 7 **at the version field** with
  its own error (beside `UnknownVersion`) whose text names it as, most
  likely, one chunk of a chunk set, so `card::decode_string` refuses it as
  well as `decode_strings`, which may add the index and count when the
  string also reads as a chunk (R0 r1 m-2); given `PayloadForm::Chunked`
  (reassembled content) version 7 stays `UnknownVersion`.
  (3) The capacity print is M13a's and M13b's
  (`m13a_create_capacity_refusal_print`,
  `m13b_upgrade_capacity_refusal_lever`); it is built on
  `ChunkCountOverMax` from `chunked::frame` (`error.rs`), which RB leaves
  as is.
  (4) The Q11 constants lose "provisional" in their names and docs
  (`PROVISIONAL_CHUNK_*`, preset id and row-mask constants); the Q1 and
  Q35 ones keep it.
  (5) The count rule is unchanged.
  (6) Decode step (0): `chunked::check_set` first runs the string layer
  (`codex32::unwrap`) over **every** string, then each chunk in the order
  given: too short (under **8** data symbols, not 9: a chunk of 8 symbols
  reads its header and fails later at the slices), version 15, chunked
  flag, then its symbol pad; `ChunkHeader::read` stops refusing a count
  of 1 and an index ≥ count, which move to the set rules.
  (7) Nothing beyond (1): the flag-clear refusal is built; its version-15
  vector is new.
  (8) The symbol pad stays as built (`parse_chunk` already refuses 5 to 7
  trailing bits and a non-zero pad bit); its three vectors are new.
  (9) The set rules in §3's order: each string's id and count against
  the first string given, per string, so the refusal names the first
  string that differs in either (the build compares every id before any
  count); every index < count, distinct, none missing, the missing one
  named by the lowest index (`ChunkMissing` lists all today), with
  `ChunkTooMany` either folded into the index rules or placed so it never
  pre-empts them (a surplus string always repeats an index, so `big +
  big[1]` is `ChunkDuplicate(1)`); then the count rule, then the slices
  (two refusals in that order, both `ChunkSizes`), then the recomputed id.
  **The independent oracle** `tests/m8_common/mod.rs` is rewritten from
  §3 *Chunked form*, not from the build (R0 r1 I-1): it writes chunk
  version 15 (`frame`) and takes an 8-symbol minimum in `parse` (it
  requires 45 bits today); `m8_chunk_count_canonical_refused`,
  `m8_chunk_split_reassemble` and `m8_chunk_vec_chunked_card` compare the
  writer against it. **Tests outside TRACE** that list the moved errors
  are updated: `m8_chunk_corpus_refusal_kinds` (`ChunkCountOne`,
  `ChunkTooMany`, `ChunkMissing`, `LoneChunk`), `m8_props.rs` (its
  refusal list) and `m8_chunk_form_diagnosed`.
  Also: decode refuses at §4 step (4) a carried md1 tree that repeats a
  placeholder index (md-codec's decoder admits it: `validate.rs` checks
  first occurrences only), with stage A's text; a card whose template has
  a hash fragment decodes and returns the warning "this card's template
  has a hash fragment: a path through it needs a preimage no kit holds,
  and mr's tests count it as never spendable" for the recovery verbs.
  RA whole-diff n-4 (re-scoped by R0 r1 m-3): the "written in 0 chunks
  as []" text is `ChunkSizes`, a decode refusal, and is unreachable (the
  string layer caps a chunk at 45 bytes and the count at 64); RB records
  it as unreachable and adds a debug assertion in `ChunkSizes`'s display
  path. RA whole-diff n-5: a comment at `header.rs` `canonical()` that
  `flags()` and `encode` call it.
- **Vectors:** every committed chunk set is regenerated (each chunk now
  begins `mr1l`), the M8 corpus and, outside it, the five framed M6
  vectors (`m6_pay_vec_f217_decode`, `m6_pay_vec_tlv_0x00_refused`,
  `m6_pay_vec_tlv_closed_set`, `m6_pay_vec_total_bits_cap_refused`,
  `m6_pay_vec_units_gt16_refused`, which begin `mr1p` today) and
  `m7_id_vec_chunked_form`, whose decode results do not change (R0 r1
  n-1); the M8 refusal vectors whose refusal moves are regenerated with
  their new refusal (I-1): `m8_chunk_vec_too_short_refused` rebuilt at 7
  data symbols, `m8_chunk_vec_count_one_refused` (a count mismatch at
  string 1), `m8_chunk_vec_index_out_of_range_refused` (the set's index
  rule), `m8_chunk_vec_too_many_refused` (`ChunkDuplicate(1)`),
  `m8_chunk_vec_index_gap_refused` and
  `m8_chunk_vec_repair_index_gap_refused` (the lowest missing index); every vector's Q11 tag is dropped from the manifest
  (Q1 and Q35 tags stay; the version-7 vectors carry Q1); the existing
  M8 refusal vectors whose refusal moves under step (0) or the set-rule
  order are regenerated with their new refusal named in the commit
  message; new: the version-0 chunk, the version-15 flag-clear chunk
  (first symbol `7`), the three symbol-pad cases, the version-7 single
  string and reassembled content, the step (0) and set-order cases, the
  repeated-placeholder card (`m6_pay_vec_repeated_placeholder_refused`, a
  `tr()` card written by a test writer, since `mr` never writes one) and
  a hash-fragment card.

#### Stage C — the counting reading and the one closed test (M9)

- **RED rows (10 new):** `m9_paths_counting_reading`,
  `m9_paths_counting_hash_infinite`,
  `m9_paths_counting_multi_not_enumerated`,
  `m9_paths_counting_lock_rates`, `m9_paths_counting_binding_lock_tie`,
  `m9_paths_quorum_definition`, `m9_paths_quorum_linear_test`,
  `m9_guard_within_under_one_test`, `m9_guard_vec_template_older_tie`,
  `m9_guard_readings_thousands_separators`.
- **Changed (2):** `m9_guard_template_short_older` ("under" closed: the
  warning fires at `older(2016)`), `m9_guard_delta_duration` ("≈ 102.4
  days", one decimal, where `guard::delta_duration` rounds to whole
  days).
- **Confirm (5):** `m9_cost_thresh_subsets`, `m9_guard_thresh_path_enum`,
  `m9_guard_readings_paths`, `m9_paths_lockset_scope` (lock-set paths
  stay for the slot-0 comparisons, the cost and the key-naming prints),
  `m9_guard_readings_after_n_days_family`.
- **Code:** `paths.rs` gains the counting reading: `v(S)` over a member's
  tree bottom-up, from the descriptor layer (R0 r1 n-2: `wsh`/`sh` pass
  through; `wpkh`/`pkh` and a key-path-only `tr()` are a key; an
  unspendable `tr()` internal key is ∞; a `tr()`'s key path and leaves
  are alternatives) down (key 0 or ∞, constants, a lock's wait at the test's
  rate 660/600/540 s, `and` = max, alternative = min, `thresh` k-th
  smallest, a `multi` fragment 0 when S holds k keys, a hash fragment ∞,
  wrappers pass-through), each value carrying the lock that sets it,
  ties to the sub first in script text order (a row's added lock
  included: the build's node ids put an added lock after the tree, so the
  tie must follow text order, not node id); the quorum test (S of two or
  more seats with v(S) < v(S \ {τ}) for every τ) by §6's linear
  read-once test, with a property test against the 2ⁿ scan on random
  trees. **`TooManyPaths` and `MAX_PATHS` stay** (R0 r1 I-2): §6 keeps
  the 4,096-path work bound for `tree_paths` and `subset_paths` (lock-set
  comparisons and cost, §6 L6623, §7 L7486), and
  `m9_guard_readings_paths` confirms it; stage C adds v(S) beside the
  split-multi enumerator (`split_multi`, `signer_paths`,
  `member_subset_paths`), which stage D removes once its `kits.rs`
  callers have moved. `m9_paths_counting_multi_not_enumerated` pins that
  v(S) never enumerates. `guard.rs`: the template `older()` warning's two
  strict comparisons become `≤` (blocks, and time `512·v ≤ 2016·660`;
  R0 r1 m-4); `Tie` lives in `hot.rs` and loses `Strict` in stage D;
  `delta_duration` prints one decimal. The separator audit walks
  every message of `mr-codec` with a number (heights, block counts,
  amounts, Unix times) and asserts `tip::fmt_int` grouping, and asserts
  none in script, descriptor or template text, command lines, flag
  values, or word, child and address indexes.
- **Vectors:** the template `older()` tie vector; the counting reading's
  hash-fragment and 15-of-31 `multi_a` vectors.

#### Stage D — key-set tests, stub check, heir order, texts (M10a)

- **RED rows (8 new):** `m10a_stub_mismatch_verify_fails`,
  `m10a_kit_heir_tests_all_before_rerun` (errata E37; RA whole-diff m-1),
  `m10a_hotcold_vec_multi1_passes`,
  `m10a_hotcold_vec_or_d_pkh_older144_refused`,
  `m10a_hotcold_vec_dominated_path_passes`,
  `m10a_hotcold_vec_time_older2016_tie_refused`,
  `m10a_c1_vec_same_seed_multi2_not_survivable`,
  `m10a_seat_candidate_binding_disputed` (checked first: a RED that
  passes at once moves to Confirm).
- **Changed (11):** `m10a_kit_heir_spends_today_refused`,
  `m10a_kit_heir_spends_today_other_rows_note`, `m10a_c1_survivable_rule`,
  `m10a_hot_parent_single_sig_root_warn`,
  `m10a_hot_no_cold_owner_key_warn`, `m10a_hot_cold_path_locked_text` (each
  now by stage C's counting reading, not by enumerated signer paths),
  `m10a_hotcold_one_template_test` (the quorum definition; "under"
  closed, `Tie::Strict` goes), `m10a_kitnote_hot_empty_list_form` ("tip
  1,250,000" with separators, E35's bare-height bullet superseded),
  `m10a_words_one_sentence_letters_differ_refused` (r43 M-11's text "these
  words are valid in <lists>: one seed, but letters <K> and <L>: add
  `--seed-language <n>=<lang>`"),
  `m10a_seat_for_spend_fingerprint_differs_display_only` (r44 N-3's
  text; the whole policy), `m10a_hotchild_sibling_letters_not_taken`
  (RA whole-diff m-2: `HotHistory::other_card_letters` is read; the
  search still ignores those letters for freeness and reports a chosen
  child whose letter a `--bundle-card`/`--sibling` card uses, in
  `HotChildChoice`, for M13a's warning).
- **Confirm (39):** the 33 rows marked *RB confirm* that the E29 fold
  restates (seeds, words, seating, (a0), plates, kit notes, C1 prints,
  the hot-path warning), and `m10a_stub_mismatch_refused`,
  `m10a_kit_vec_heir_older2000_refused`,
  `m10a_hotcold_vec_time_older2400_passes` and the new row
  `m10a_kit_vec_heir_older2016_refused` (rule built), and the two E29
  defaults the R0 r1 fold found untraced (m-5):
  `m10a_plate_record_fp_00000000_carried` and
  `m10a_kitnote_cheap_wallet_helper_no_clause` (checked first).
  `grep "RB confirm"` over TRACE's M10a rows lists all 39.
- **Code:** `kits.rs` `heir_tests` runs **per check** (R0 r1 m-6, E37):
  the every-seat rule over every heir role, then the test without `hot`
  over every heir role, then every `hot` rerun, so the refusal reported
  never depends on role order; `m10a_kit_heir_tests_all_before_rerun`
  asserts it with role-swapped pairs. Its spend-today tests, `survivable`, `no_cold_owner_key` and the hot-parent
  warning call stage C's `v(S)`; `hot.rs` `hot_cold_guard` decides the
  quorum by stage C's test, `Tie` loses `Strict`. Once those callers use
  v(S), **the split-multi enumerator goes** (`split_multi`,
  `signer_paths`, `member_subset_paths` and its binomial pre-check),
  with the two retired tests `m10a_signer_paths_thresh_multi_split` and
  `m10a_signer_paths_work_bound` (R0 r1 I-2); `TooManyPaths` stays.
  `plates::check_stubs` fails in `verify` (`SeatVerb::Verify` refuses
  with no override: `accept` and `witness` do not apply to it, and it
  gets its own text naming the plate, both stubs and the spec's remedy,
  "re-mint that plate before engraving", not `StubMismatch`'s, which
  names `--accept-stub-mismatch` and `--funded-address`, flags `verify`
  lacks; R0 r1 m-1; a surplus plate §2 sets aside is reported as set
  aside and fails nothing); the two texts in `error.rs` and
  `seating.rs`. RA whole-diff n-1: `KitCard::new` takes the network as a
  parameter (no `Testnet` default), and every caller passes it.
- **Vectors:** the four hot/cold vectors and the C1 `--same-seed` vector
  are library-level calls with a given `Ctx` (the E36 inputs where the
  time axis is used: zero lead in seconds, Δ_time 87,000,000 s); the
  retired tie vector is deleted; kit vectors whose notes carry a bare
  tip height change.

#### Close

- Gates, at every stage GREEN and at the close (plan §6 item 7): `cargo nextest run
  --locked` (full count quoted), or `cargo test --locked --workspace`
  where nextest is absent (the RA build box; say which ran, RA
  whole-diff m-6); `cargo test --locked --doc`; `cargo fmt --check`;
  `cargo clippy --locked --all-targets -- -D warnings`;
  **`RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
  --document-private-items --all-features`** (CI's doc job; RA's gates
  missed two `invalid-html-tag` errors in private docs, fixed on the
  build branch in `c66c037` and `d3ed896`); `bash
  ci/repro/vendor-freshness.sh`; the 115 names by exact name; the three
  retired names at 0 matched; and the corpus drift gates of every merged
  phase (M3-M10a).
- A mandatory whole-diff review (`agent-reports/whole-diff-mr-RB.md`)
  over the whole RB diff.
- Errata: E29-E34 folded by spec PR 5 (E31 amended: "under" closed; E32
  as a decode rule), E25 ruled by PR 6; E35 and E36 stay open (E35's bare-height bullet
  superseded; E36 part 2 restated per RA whole-diff m-3); E37 new (the
  refusal order across heir roles, per check), open for the spec thread;
  E38-E42 new from the RB build (see "RB build status"), open.

#### RB build status (2026-09-29, branch `rb-impl`, base `19c1306`)

Built, TDD, three commits per stage (RED, GREEN, vectors) plus two
gate fixes. nextest is absent on the build box, so each gate ran
`cargo test --locked --workspace` once, captured to a file.

- **Stage A** (M3): `e727bfe` RED, `c1b92ad` GREEN, `a75ebfd` vectors,
  `8827c0e` (a rustdoc escape the doc gate found). Rows: 9 matched, 9
  ok; at RED 7 failed and 2 confirms passed.
- **Stage B** (M1, M4-M8): `320e7ed` RED, `9d22215` GREEN, `fc63134`
  vectors. Rows: 31 matched, 31 ok. Tests: 717 passed, 2 ignored.
- **Stage C** (M9): `4e2ff7c` RED, `55f3cad` GREEN, `a32f675` vectors,
  `83bf013` (two M9 literals). Rows: 17 matched, 17 ok. Tests: 729
  passed, 2 ignored.
- **Stage D** (M10a): `b1cea6f` RED, `8df96de` GREEN, `6519a06`
  vectors. Rows: 58 matched, 58 ok; at RED exactly the 19 new and
  changed rows failed. Tests: 737 passed, 0 failed, 2 ignored.
- **Close:**
  - The 115 names by exact name: 115 matched, 115 ok.
  - The 3 retired names: 0 matched.
  - doc, fmt, clippy, the rustdoc job and vendor-freshness: OK.
  - Corpus drift (every merged phase): none.
  - The whole-diff review (`agent-reports/whole-diff-mr-RB.md`) is
    still to run.
- **Row moves (the brief's rule: a confirm row that fails moves to
  Changed, the total stays 115).** Final split: 37 new, 23 changed, 55
  confirm.
  - `m8_chunk_vec_digest_single_eq_chunked` (stage B: its manifest-tag
    assertion changes with the Q11 tags dropped).
  - `m10a_seat_a0_plate_fingerprint_differs` (stage D: it asserted the
    per-seat display-only text that r44 N-3 replaces).
  - `m10a_seat_candidate_binding_disputed` was checked first. It fails
    at RED, so it stays New.
- **Plan defects and omissions** (none halted a stage):
  - **Stage B, n-4 (defect).** The "written in 0 chunks" `ChunkSizes`
    case is **reachable**, not unreachable. Step (0)'s 8-symbol minimum
    lets a chunk carry 0 bytes, so a set whose content is under 2 bytes
    passes step (0) and reaches the count rule with no writer slicing.
    The build puts the debug assertion in `check_set`, scoped to that
    case, and gives the empty `want` its own text (errata E38).
  - **Unnamed vectors that drifted as a direct result of a planned text
    change:**
    - A: `m10a_seat_policy_vec_dropped_seat_refused`.
    - B: `m6_pay_vec_f217_md1_chunked`, a sixth framed M6 chunk set.
    - C: the separator audit's five, `m4_hdr_vec_anchor_height_refused`,
      `m5_row_vec_arg_wait_65536_refused`,
      `m5_row_vec_arg_wait_zero_refused`,
      `m6_pay_vec_total_bits_cap_refused` and
      `m8_chunk_vec_frame_over_64_refused`.
    - D: `m10a_refuse_words_letter_ambiguous` and
      `m10a_seat_vec_plate_fingerprint_differs`.

    No other vector drifted.
  - **Stage C (omission).** `m9_guard_min_delta` and
    `m9_guard_dates_9min` assert the whole-day duration; their literals
    follow "≈ 102.4 days".
  - **Stage D (omissions).**
    - `HotChildChoice` did not exist. RB adds `hot::hot_child_choice`
      returning it; `hot_child_search` is unchanged.
    - The candidate/binding row needed library support the plan does
      not list. `plates::fingerprint_disputes` is added.
      `check_bindings` accepts such a plate in `export` and
      `member --for-spend`, with the warning. `seat_keys` in a recovery
      verb no longer lets a fingerprint-differing plate decide a seat on
      a shared origin path (errata E42).
    - `m10a_kitnote_cheap_wallet_not_restorable`,
      `m10a_kitnote_hot_upgrade_00_today` and
      `m10a_kit_vec_hot_branch_after1300000` carry the tip note, so
      their literals take separators.
  - **Stage D (reading).** A hash fragment cannot reach the kit or
    hot/cold tests. `create`'s template parse refuses it in this
    release, so the changed M10a rows show the counting reading with
    multis the build's enumerator refused (`TooManyPaths`). The ∞ of a
    hash fragment is pinned at M9 (`m9_paths_counting_hash_infinite`).
  - **Stage D (reading).** Hot/cold vector letters are by **stored**
    seat, in order of first occurrence. The dominated-path template's
    typed @2, @0, @1 are seats 0, 1, 2 (errata E41).
- **Whole-diff review fold** (`agent-reports/whole-diff-mr-RB.md`,
  AMBER: 0 critical, 1 important, 4 minor, 4 nit). Commits `644178d`
  report, `adb4263` RED, `02e3064` GREEN, `c5c651a` vectors, `05ebb94`
  rustdoc escape, then docs.
  - **Plan defect (I-1).** Stage C's separator audit was specified over
    "every message of `mr-codec`", but built over the vector corpus only,
    which missed the tip line, the tip-check refusal, the time-axis guard
    lines and most `Error` quantities. The fold groups them and adds two
    audit rows over every `Error` variant's `Display` and every guard's
    lines (`m9_guard_separators_error_display`,
    `m9_guard_separators_guard_lines`); the corpus audit keeps a floor
    per printed key (M-1).
  - M-3 adds `m3_lexer_hash_fragment_tree` (the tree walk after the
    text scan); M-4 adds `m10a_kit_spends_today_minimal_set_order` and
    one vector; M-2 is a FOLLOWUPS entry for the spec PR 7 fold; the
    four nits are doc comments.
  - Close: 741 passed, 0 failed, 2 ignored; every other gate OK; 119
    names (115 + 4) by exact name, 119 ok; the 3 retired names 0
    matched; no vector drift beyond the one added.

### RC — re-anchor the merged code to spec `90ce628` (§5a, §6 *Ranges and bounds*, §7 kit notes; RB r2 leftovers)

**Why a phase.** RB brought P0 and M1-M10a to `e69c7f1` and is merged
on the build branch at `bbcd8fa` (741 tests; whole-diff review r2 GREEN
with 1 minor and 2 nits left). Spec PR 7 then recorded the owner's
"Also suggest it" ruling on the Q11 lever (`772c035`) and folded the
build errata E35-E37 (`a6b7d3d`) with review rounds r50 (`ef84ad7`) and
r51 (`90ce628`). Its status entry lists build impacts (1)-(11): most
confirm what RA and RB built, two change merged code ((3) the deadline
tie under `--min-lead 0`, and (6) the restored refused-removal vector),
and (8)-(11) are kit-note and print rules, checked here for the lines
the library emits and left to M11, M13a and M13b for the rest. RC is
small: it runs before M10b so that M10b and the CLI phases start from
code that matches `90ce628`. TRACE marks the rows ("How to read": **RC
(behaviour changes at `90ce628`)**, *RC confirm*, and the table "Added
by the RC re-anchor"); its "Re-anchor log (`e69c7f1` → `90ce628`)" and
plan §16 record the trace.

**Inputs.** Spec **`90ce628`, spec PR 7's head** (branch
`claude/project-thread-4lxmv5`, reviewed through r51, **not merged**).
The RC worktree's `design/SPEC_refugium_mr1.md` is taken from the
fetched branch (`git show 90ce628:design/SPEC_refugium_mr1.md`,
byte-identical), not from a merge. Before RC is dispatched, check PR 7's
state: if it merged at `90ce628` (or with a merge commit whose spec file
is identical), RC's inputs stand; if the spec moved, the diff from
`90ce628` is re-checked the same way (§6 item 2) and RC's R0 re-runs.
Base: the build branch `claude/project-thread-o0042a` at `bbcd8fa`.
Baseline unchanged: md-codec tag `md-codec-v0.48.4` (`6cf6599`),
rust-miniscript `ff4732e`, ms-codec 0.9, mk-codec 0.5. `mr-codec` only;
no dependency changes, so `vendor/` does not change.

**Rows.** 21 names (after the R0 r1 fold, §16): the 2 new rows of M3
and M9 in TRACE's RC table, the 7 rows marked **RC (behaviour changes at
`90ce628`)** (4 in stage A, 3 in stage B), and 12 *RC confirm* rows (11
in the main table, 1 in the RC table). Each runs by exact name (`-E
'test(/(^|::)<row>$/)'`) and the phase-close commit quotes the count against
21. The 7 changed rows keep their names and change or add assertions. No row is retired. Every earlier row must still pass (full
count quoted).

**Order.** One implementer, one worktree (never under `/tmp`). Stages A
and B, independent of each other; A first because it is the only one
that changes behaviour. Each stage is a RED commit (stage A: its 2 new
rows and 4 changed assertions, failing; stage B: the five added cases
of its 3 changed rows and the new placement test, written first), a
GREEN commit and a vectors commit. Stage B's added cases pin behaviour
R0 r1 found in the code, so they are expected to pass at RED; the
commit message records which did, and a case that fails is fixed in
stage B's GREEN. Every stage's GREEN commit runs the corpus drift gates
of every merged phase (M3-M10a). **A RED row that passes at once** moves
to Confirm in the stage's commit message and TRACE, and **a Confirm row
that fails** moves to Changed the same way; the count stays 21. Tests
outside TRACE that assert a moved text or verdict are updated in the
same stage and named in its commit message.

#### Stage A — the deadline tie, the refused removal, RB r2 leftovers (M3, M9)

- **RED (2):**
  - `m3_walk_vec_remove_or_i_in_or_d_x_refused` (build item (6), r50
    I-2): `wsh(or_d(or_i(pk(@0),and_v(v:pk(@1),pk(@2))),pk(@3)))` with
    `pk(@0)` off: the template is sane; the member, with X
    `and_v(v:pk(@1),pk(@2))`, is refused by the member row check (P)
    with rust-miniscript's "requires its left child be dissatisfiable",
    checked against rust-miniscript `ff4732e` in the test. The build's
    own `m3_walk_vec_remove_in_or_d_x` shape stays beside it. If the
    build already refuses it (the row check exists since M3), the row
    passes at once and moves to Confirm; the vector is added either
    way.
  - `m9_guard_deadline_lock_at_tip` (build item (3), r50 I-1, r51 N-2;
    FOLLOWUPS `mr-pr7-min-lead-zero-deadline-tie`): under `--min-lead 0`
    a lock exactly at the tip passes; one before it is "already past";
    one at the tip under a positive lead is "closer than --min-lead to
    the tip"; both axes (a height lock against `--height`, a time lock
    against `--time`). One case chains `eval::try_first_receivable_epoch`
    at lead 0 into `deadline_verdict` and asserts the epoch it hands out
    passes.
- **Changed (4):**
  - `m9_guard_readings_ranges_bounds`: the tie reading and the doc
    comment that pins the old one.
  - `m9_guard_deadline` (R0 r1 I-1): it asserts a lock equal to the tip
    (`after(1260000)` at tip 1,260,000, lead 30 days) is "already
    past"; after `v < now` it reads "closer than --min-lead to the tip"
    (still refused). The assertion changes to that, and a case one
    block before the tip keeps "already past".
  - `m9_guard_vec_open_block_cancel`: rebuilt with the spec's inputs
    (`--delta-seconds 87000000`, `--min-lead 0`, tip time
    1,787,000,000; the build's vector uses 31,536,000 s); outcome still
    "not open".
  - `m9_guard_readings_thousands_separators` (RB r2 m-1, n-2): the
    lock-up gap line and `fmt_duration`'s day count, and `card.rs`'s
    `PayloadDecode` "a run of … bits in … bytes", group with
    `tip::fmt_int`; the audit adds a guard-lines fixture of at least
    1,000 days (a lock-up gap or a `--small-delta` scan time) and a
    `PayloadDecode` case over 999 bits.
- **Confirm (2):** `m3_walk_vec_remove_andor_z_in_or_d_x` (E36 (1), the
  spec's corrected vector, requoted), `m3_eval_removal_table` (r51 N-5:
  the split's own type is its basic type).
- **Code:**
  - `guard.rs` `deadline_verdict`: `if v <= now` becomes `if v < now`
    ("already past"); `v == now` falls to the lead test, so it passes
    at lead 0 and is "closer than --min-lead" at a positive lead. The
    lead test's `v - now < need` is unchanged (a lock exactly
    `--min-lead` after the tip passes).
  - `guard.rs` the lock-up gap line (`deposit at least {gap} days before
    the deadline`, RB r2 cited L1286): `tip::fmt_int(gap)`.
  - `guard.rs` `fmt_duration`: `tip::fmt_int(tenths / 10)`, as
    `delta_duration` does.
  - `card.rs` `BitRun::new`'s `PayloadDecode` (RB r2 cited L144): both
    numbers through `tip::fmt_int`.
  - `error.rs` (RB r2 n-1, code only, no row): move `grp` and its three
    doc lines above `chunk_sizes_text`'s doc block (cited L1901-1912),
    so each doc comment sits on its own function.
  - R0 r1 nits (comments only, no row):
    - n-1: `kits.rs` `slot0_opening`'s doc comment states E35's rule
      ("from <date>" needs an absolute lock later than the tip and at
      least as late as the tip plus the relative lock), not "at least
      as late as the relative one".
    - n-2: the pre-E36 comments are reworded, the anchored lock sitting
      at the tip, not "already past": `tests/m3_walk.rs` L726-727 ("the
      spec text's `and_v(v:X,Y)`" becomes the admitted `andor(X,Y,0)`),
      `crates/mr-codec/src/corpus_m10a.rs` L705, `tests/m10a_kits.rs` L2155 and
      `tests/m10a_hot.rs` L1088.
    - n-3: `guard.rs` `deadline_verdict`'s doc comment (L1443-1447)
      states the new tie: a lock at the tip passes at lead 0 and is
      "closer than --min-lead" at a positive lead; one before the tip
      is "already past".
- **Vectors:** the block-cancel vector regenerated with the spec's
  inputs; one new M3 walk vector (the `or_i` removal refused); one M9
  deadline vector per case of the tie (at the tip at lead 0, before
  the tip, at the tip at a positive lead); the separator fixtures.
  Every other merged vector must not drift; a vector that drifts only
  because a printed day count or bit count now takes separators is
  regenerated and named in the commit message.

#### Stage B — confirm the E35-E37 fold and the kit-note placement (M10a)

- **Changed (3; R0 r1 I-2: the tests gain the cases that pin E35 and
  r50 M-2, which the code builds but no test asserts):**
  - `m10a_kitnote_hot_empty_list_form`: (1) two hot-only paths at slot
    0 whose earliest opening differs between 660 s and 540 s, asserting
    the 660-s choice and its own 540-s date; (2) an absolute lock at or
    before the tip with a relative lock, giving "after N days"; (3) an
    absolute lock after the tip but earlier than the tip plus the
    relative lock, giving "after N days".
  - `m10a_kitnote_hot_upgrade_00_today`: (4) an `upgrade` whose first
    receivable epoch is 0 with the hot branch open at (0, 0), giving
    the lead sentence.
  - `m10a_kitnote_cheap_wallet_not_restorable`: (5) the `upgrade`
    cheap-wallet clause with the lead ("spends the hot path at (0, 0)
    today, <at slots … | at slot 0 …>, and this wallet today"), in a
    non-`hot` kit.
- **Confirm (10):** `m10a_kitnote_placement_order` (checked first, in
  the RC table: build items (8), (11)), and, in the main table,
  `m10a_kit_heir_tests_all_before_rerun`,
  `m10a_kit_hot_rerun_every_seat_first`,
  `m10a_hot_vec_no_cold_owner_key`,
  `m10a_kitnote_seat_origin_paths`,
  `m10a_kit_vec_heir_older2400_passes`,
  `m10a_kit_vec_heir_older2000_refused`,
  `m10a_kit_vec_heir_older2016_refused`,
  `m10a_hotcold_vec_time_older2400_passes`,
  `m10a_hotcold_vec_time_older2016_tie_refused`.
- **Lead units (R0 r1 m-2).** The five E36 library vectors pass
  `lead_blocks: 4_320` with `lead_seconds: 0` (the hot/cold cases also
  `delta_height: Some(52_560)`), not `Lead::from_days(0)`. The height
  lead is inert there (the tests decide on the time axis alone), so the
  outcomes are the spec's; the confirm notes say so. They stay as
  built; M13a's CLI vectors run `--min-lead 0`, zero in both units, and
  do not copy 4,320 (M13 note).
- **Code:** none expected. `m10a_kitnote_placement_order` is a new test
  over `kits.rs` `kit_notes` for heir, co-signer, helper and creator
  kits: the ordered run is the creator's hand-out consents, then
  privacy, the origin paths, "read by `mr`", the parent-plate line and
  the block table, with every other line (set id, digest, passphrase
  test, language lines, the creator's parent fingerprint, hot-child
  notes, other rows, cannot-restore, extra plates) before the run. If
  it fails, it moves to Changed and `kit_notes` is reordered.
- **Deadline tie interplay.** The five E36 vectors put the anchored
  lock at the tip at lead 0. They test the heir and hot/cold tests, not
  the deadline guardrail, so stage A's change does not move them; if a
  vector does run the guardrail, it now passes it, as the spec says.

#### Close

- Gates, at every stage GREEN and at the close (plan §6 item 7): `cargo
  nextest run --locked` (full count quoted), or `cargo test --locked
  --workspace` where nextest is absent (say which ran); `cargo test
  --locked --doc`; `cargo fmt --check`; `cargo clippy --locked
  --all-targets -- -D warnings`; **`RUSTDOCFLAGS="-D warnings" cargo doc
  --locked --workspace --no-deps --document-private-items
  --all-features`**; `bash ci/repro/vendor-freshness.sh`; the 21 names
  by exact name; and the corpus drift gates of every merged phase
  (M3-M10a).
- A mandatory whole-diff review (`agent-reports/whole-diff-mr-RC.md`)
  over the whole RC diff.
- Errata: E35-E37 folded by spec PR 7 (at `90ce628`, not merged); E38-E42
  (from the RB build) are not in PR 7 and stay open for the spec thread
  (FOLLOWUPS `mr-spec-errata-e38-e42`); their rows keep RB's defaults.

#### Stage C — E38-E42 at `9c0dc44` (M8, M10a; added during the build)

Spec PR 7 moved to `9c0dc44` while RC was being built. `1b86496` folds
build errata E38-E42 and `9c0dc44` folds r52. The coordinator added this
stage, with RED, GREEN and vectors commits, and 7 new TRACE rows that
quote `9c0dc44` (TRACE "Added by RC stage C"):
- E38 (build item (1), r52 M-1-M-3): two vectors refused at
  `ChunkSizes` with the under-2-bytes text, `<got>` in index order:
  `m8_chunk_vec_two_empty_chunks_refused` (two 8-symbol chunks, [0, 0])
  and `m8_chunk_vec_one_byte_pair_refused` (a 9- and an 8-symbol chunk,
  [1, 0]).
- r52 M-4 (item (2)): every `create` print that names a seat uses the
  stored numbering. `m10a_kit_prints_stored_numbering` checks this with
  a template typed out of first-appearance order. The typed `@j` beside
  each seat is M13a's role-table print.
- E40, r52 M-5 (item (3)): σ and the quorum seat are each the lowest
  such seat (`m10a_hotcold_sigma_lowest_seat`). Two refusal vectors:
  `m10a_hotcold_vec_sigma_in_both_refused` and
  `m10a_hotcold_vec_thresh_same_seed_refused`.
- E42, r52 M-6 (item (5)): an `export` binding case,
  `m10a_seat_export_binding_disputed`.
- Code: none expected (the spec calls each item the build's default).
  The spec file is taken byte-identical from `9c0dc44`, and the TRACE
  quotes are re-checked there.

#### RC build status (2026-09-29, branch `rc-impl`, base `b906e28`)

Built, TDD. nextest is absent on the build box, so each gate ran `cargo
test --locked --workspace` once, captured to a file. Rows ran by exact
name (`-- --exact`).

- **Stage A** (M3, M9): `b824411` RED, `9e2ce6a` GREEN, `6a284d1`
  vectors. 8 names, 8 ok. At RED 6 failed and 2 passed.
  `m3_walk_vec_remove_or_i_in_or_d_x_refused` failed only on its missing
  vector, so it moved to Confirm. Tests: 743 passed.
- **Stage B** (M10a): `0d9632c` RED, `f84e50b` GREEN (empty: no code).
  There is no vectors commit, because none changed. 13 names, 13 ok, all
  ok at RED as planned. Tests: 744 passed.
  - **Departure:** case (1) of `m10a_kitnote_hot_empty_list_form` (R0
    r1 I-2) cannot be built. No template `mr` admits has two paths the
    hot seat alone signs: in sane miniscript every disjunction needs a
    signature-bearing (`s`) branch and `thresh(k)` needs n-k of them, so
    at most one satisfaction is keyless; the placeholder may not repeat
    and hash fragments are refused (general argument: E43, review m-2).
  - The case asserts those refusals instead, and pins the chosen path's
    own 540-s opening. This is a plan defect, recorded as errata E43
    (FOLLOWUPS `mr-spec-errata-e43`).
- **Stage C** (M8, M10a; `9c0dc44`): `802cc92` (spec file), `b25b6c8`
  RED, `fc20993` GREEN, `df34375` vectors. 7 names, 7 ok. At RED 4
  failed (only for missing vectors) and 3 passed (Confirm). Tests: 751
  passed, 0 failed, 2 ignored.
- **Close.**
  - The 28 names (21 planned, 7 of stage C) ran by exact name: 28
    matched, 28 ok. The split is 5 new, 7 changed and 16 confirm.
  - Every other gate passed: doc, fmt, clippy `-D warnings`, rustdoc
    `-D warnings` and vendor-freshness. The corpus drift gates of M3-M10a
    pass.
  - Vectors are exactly those the plan and stage C name (TRACE "RC build
    log").
  - The whole-diff review (`agent-reports/whole-diff-mr-RC.md`) is to
    follow.
- **Other departures:**
  - The deadline-tie vectors are three files, one per case, each on
    both axes.
  - The separator fixtures are one audited corpus vector,
    `m9_guard_vec_separator_fixtures`.
  - `m3_walk_vec_corpus` (outside the names) gains the new `or_i`
    member in its row-check list.

### M11 — read-side CLI

- clap 4 derive; `decode`, `verify` (`--set-id`, `--digest`,
  `--against`, `--keys`, `--seeds`), `repair`, `units`, `member` (`--as
  descriptor|md1|policy`, `--for-spend` JSON, `--compromised`), `address`
  (`--index`, `--change`, `--compromised`; always "check this address on
  a signer's screen"), `current`; `--keys-file` wherever the synopses
  allow it.
- Seed-taking verbs take `--seed-language` and
  `--accept-seed-language`; `verify` prints the seat each plate filled
  ("plate 2 → seat @2") and applies (a0); `address --compromised` prints
  the keeps-hot-path refusal, or at a hot-`off` row only the "retired"
  refusal with one "this row leaves these paths" line; `address` prints
  every hand-out refusal, the open one first, and its open refusal names
  the slot-0 paths the row locks and the qualifying rows; `current`
  takes `--min-lead` and prints "a lead of at most <L'> still reaches
  epoch <E>" apart from "this slot ends at …", and refuses "this slot
  ends within the heir's scan". RED: the keyed-card `verify`, `member`
  and `address` vectors and the extra-plate rehearsal vector.
- **Seated xpubs into policies** (M3 review I1, §13; FOLLOWUPS `mr-bip388-seated-xpubs`): `member --as policy` hands `bip388_policy` a `Seat` (full xpub and master fingerprint) for every seat a seed or mk1 plate filled, and sends a signer only `for_registration` output; a non-registrable policy is shown through `display_only` with its card-only keys and what to supply (on a `--no-fingerprints` card the seat's master fingerprint too). TRACE `m11_member_policy_signer_exact_xpubs`: each key-information string equals what the device derives at that origin, parent fingerprint included.
- Per-verb Liana rows: `member` and `address` outputs for a `-tr` member with c ≥ 2 equal `render_member`'s (TRACE `m11_*_liana_c_ge2`; `export`'s is M12's, and M14 checks one address against Core's `deriveaddresses`).
- **Rows added at `5a12acd` (17; TRACE "Added by the RA re-anchor", M11):**
  `member --as policy`'s per-seat xpub text and seat check on stderr,
  the card-only line and the card-only seat list, and the three policy
  vectors (fully keyed 2-of-3 with seeds A, B; signet `tpub`; dropped
  seat refused) over RA's library policy; `verify` prints the seat check
  beside each plate's seat (`m11_verify_print_plate_seat` changes) and
  for every Pubkeys-TLV seat; `member --for-spend` prints the network
  and coin type it used and gives **no** TLV network warning
  (`m11_member_forspend_network_warn` is retired) and its recipe's step
  (4) compares seat checks; `current` prints each `older()` path's
  opening and warns below the lead, answers at a tip past 2038, and says
  "the set's time members ended 2038-01-19"; every `--time` parses a
  u32; the epoch-21 hand-out vector; the over-80-symbol F-217 md1 card
  printed as chunks by `decode` and `member --as md1`. The hand-out
  "key @i alone spends" (`m11_address_single_key_warn`) decides at
  660 s, "within" closed (E31), and prints N at 540 s, rounded down,
  in hours under a day (E33), through RA's `opens_soon`.
- **At `e69c7f1` (3 added rows, 6 notes; TRACE "Added by the RB
  re-anchor", M11):** `verify` **fails** on a stub mismatch, naming the
  plate and both stubs, except a surplus plate set aside
  (`m11_verify_stub_mismatch_fails`, over RB's `check_stubs`; the
  `--keys` flag row carries the note); the recovery verbs (`decode`,
  `verify`, `export`, `member --for-spend`) print the hash-fragment
  warning; `current`'s N in hours under a day and "less than 1 hour",
  its lead test on the exact wait in seconds with "refresh each UTXO at
  once" under an hour (`m11_current_older_hours_form`,
  `m11_current_older_below_lead_warn`); "@i alone spends" is one line per
  seat whose {@i} satisfies an open signer path by §6's counting reading
  (`m11_address_single_key_warn`); `member`'s registration note names
  card-only seats with the per-seat texts RB stage A writes. Every
  printed number keeps RB's thousands-separator rule (never in script
  text, command lines or flag values).
- **At `90ce628` (1 added row, 1 note; TRACE "Added by the RC
  re-anchor", M11):** `units` (and `decode`) mark the `pk(@0)` unit of
  `wsh(or_d(or_i(pk(@0),and_v(v:pk(@1),pk(@2))),pk(@3)))` as one whose
  `off` would be refused (`m11_units_vec_or_i_removal_marked`, over RC
  stage A's vector; `m11_units_mark_refusable_ops` carries the note).
- Golden strings (insta) for every pinned output text, including I1's:
  the same-slot migrate-on-spend advice of `member --for-spend` and the
  §7a step texts. The flag-coverage test goes live.

#### M11 build status (2026-09-29, branch `claude/project-thread-o0042a`)

Built against spec `9c0dc44`, TDD, stages S1 (decode, units, repair), S2
(verify, `--keys-file`), S3 (member), S4 (address), S5 (current and the
cross-verb rows) and S6 (insta goldens, flag coverage live, the F-217
`member --as md1` vector); commits and counts in TRACE "M11 build log".
All 201 live M11 rows pass by exact name. Two spec errata and the
build's readings: E45. The hand-out logic lives in `mr_codec::handout`
and `mr_codec::current`, so `mr-cli` stays thin. Not built here: the
BIP-39 passphrase prompt (FOLLOWUPS `mr-m11-passphrase-prompt`). The
toolkit manual's `mr` chapter is mnemonic-toolkit `8aa1a9d`. The
mandatory whole-diff review (`agent-reports/whole-diff-mr-M11.md`) is
GREEN with fixes (0 Critical, 3 Important, 9 Minor, 7 Nit); its fold adds
18 rows (TRACE "Added by the M11 review fold"; 219 live M11 rows), the
readings in E45, and two FOLLOWUPS items (`mr-m11-manual-ci-mr-bin`,
`mr-m12-forspend-bindings-library`).

### M12 — `export`

- `--card`, `--keys|--seeds`, the range (`--height --time [--horizon]` |
  `--epochs a..b` | `--exhaustive`), quick scan windows of 1000 with a
  probe call and an explicit `"range"`, `--next` grammar, `--history`
  (gap-20 for Electrum/Esplora; one Core `importdescriptors` at [0,999]
  with `timestamp:0`), `--child` and its checks, child discovery
  (excluded from `--history`), `--try-seatings [K]`,
  `--no-child-discovery`, `--heir-file` with its privacy warning,
  batches ≤ 1,000,000 scripts; the seed-language flags; (a0) in
  `export` (a mismatching plate or seed set aside with a loud warning,
  never refused; a letter with a keyed seat never collides; keyed seats
  add no seating factor). RED: the keyed-card `export` vector.

- **Rows added at `5a12acd` (4):** the Core-version line beside the
  quick-scan calls and in the heir file (v24 `wsh()` miniscript, v26
  `tr()` leaves), the descriptor-parse-error text, the gap-20 note, and
  the epoch-21 `export` vector. `m12_export_vec_r21i3_child_seating`
  seats from the r21 I3 kit as now issued with `--heir-holds-hot-path`.
- **At `e69c7f1` (1 note):** `export` **warns** on a stub mismatch (it
  sets the plate aside, never refuses; `m12_export_stub_mismatch_warn`),
  and prints the hash-fragment warning as a recovery verb.

### M13 — `create` (M13a) and `upgrade` (M13b)

- `create`: template or `--template-preset` (six presets) through D4;
  roles, kits and C1 extras; seat map, flag, `--word1`,
  `--accept-typed-letter`; bundle list; rounds; the sibling question
  (`--sibling`, `--sibling-keys`, `--no-other-cards-on-these-paths`) and
  collision; `--epochs` and anchor-only cards; per-row guardrail verdicts
  and consents; spending cost (the spec's 68.0 / 57.5 / 104.5 / 108.75
  vectors); Jade warnings; the hot seat (`--hot-child`, floor and history
  inputs, `--hot-on`, `--compromised`, `--retire-child`,
  `--first-hot-child`, `--hot-cold-seed`); the closing print, now with
  the keep-old-extra-plates line on every run, one extra-plate `verify`
  rehearsal line per seed, and for each non-English seed the consent
  warning, the plate check and a signet rehearsal line; the default
  refusal of a `0x00` plate the run shows to be non-English; the
  seed-language flags; D7's mainnet refusal. The four `create` prints
  once filed under M13b (earliest epoch, internal-key notice, row echo,
  reserved-child advice) are M13a's.
- `upgrade <md1>`: witness options, shared letters by fingerprint, (0,0)
  equality, the printed difference; `upgrade` mints C1 extras as
  `create` does, with the keyed-seat exception (the spec's keyed-`@0`
  2-of-3 vector); the `0x00` non-English refusal against the md1's
  xpubs or fingerprints; the seed-language flags.
- `create`'s "Order of a move" print (`m13a_create_print_order_of_move`)
  carries `5a12acd`'s step (4): a replaced seed's ms1 plate is kept too,
  and a new seed reusing its letter puts two seeds of one letter in
  those kits, which `create` warns of.
- The hot-child floor rules follow the spec head; Q25 is closed as an
  owner ruling ("Keep all", folded at `eb21af5`), so no row is gated on it.
- **Rows added at `5a12acd` (M13a 13, M13b 4):** `--heir-holds-hot-path`
  on both verbs (RA stage D writes the admission in `create` mode only)
  with the "hands the hot path to heir <name>" print and the "not needed
  here" warning; **M13a writes their library half**, the kit builder's
  report of which roles the flag admitted and whether it admitted none
  (not produced on a run the every-seat rule or the test without `hot`
  refuses); `upgrade` runs the rerun "epoch 0 included", and **M13b
  writes that library half**, the builder's `upgrade`-mode rerun at
  epoch 0 and at the first receivable epoch, wherever the test without
  `hot` passes (`m13b_upgrade_heir_holds_hot_path_epoch0`,
  `m13b_upgrade_heir_holds_hot_path_first_epoch`; R0 r1 I-2 and r2 m-1
  of RA: no RA row asserts either, so neither ships untested in RA);
  M13a's and M13b's dispatch and whole-diff review therefore cover
  `crates/mr-codec/src/kits.rs`, with the r21 I3 `upgrade`
  vector (epoch 0 warns, epoch 1 decides); the bundle list written in ascending order
  (vector) and refused above 16 entries after merging; the
  `create --min-lead 6` reorder refusal (r37 N-1); the hot-child and
  `--sibling` letter-reuse warnings (by fingerprint, by
  `--sibling-keys` xpub, letter-only); the key-count and signer-cap
  line (a `UNSPENDABLE(liana)` key counted, also in the Jade line); the
  repeated-placeholder warning (RA stage E must land first: errata E32
  is a build limitation, held only on the owner's open choice); the
  preset-menu privacy line; a time delta at a tip past 2038 refused.
  The r35 N-3 capacity refusal is now spec text in both verbs. Every
  `create`/`upgrade` vector with `--hot-child` passes
  `--first-hot-child <parent>`.
- **At `e69c7f1` (added rows M13a 1, M13b 3; notes on M13a 3, M13b 2):**
  the up-front capacity refusal (§7 `create`, PR 6 build item (3)) prints
  the header bytes, the payload bytes (P), the bound (64 × 45 bytes) and
  the lever, "the slot table (fewer rows or the `classic` preset)", over
  RB's over-cap message; it also names `--no-fingerprints` when the card
  is to carry a Fingerprints TLV (`create`, the default) or when
  `upgrade` adds one the md1 lacked, unless two of the wallet's seeds
  share a letter (`m13a_create_capacity_refusal_print`,
  `m13b_upgrade_capacity_refusal_lever`; the §9 Q11 sub-item, ruled by
  the owner as the spec's default, "Also suggest it", 2026-09-29 05:37,
  so neither row carries a gate); `create` refuses a repeated placeholder with the
  lexer's pinned text (E32 folded; RB's lexer) and a hash fragment
  (RB stage A); `upgrade` refuses both on its md1 input, before any
  miniscript parse (`m13b_upgrade_repeated_placeholder_refused`,
  `m13b_upgrade_hash_fragment_refused`); `upgrade`'s epoch-0 heir warning
  and the heir tests use the counting reading and RB's two-pass heir
  order; the hot-child letter-reuse warning reads RB's `HotChildChoice`
  report; `KitCard::new` takes the network (RB, RA whole-diff n-1), so
  `create` passes `--network`'s; the `0x00` non-English refusal row
  carries its `e69c7f1` note.
- **At `90ce628` (added rows M13a 1, M13b 1; notes on M13a 6, M13b 2):**
  `create` admits `--min-lead 0` and the E36 vectors pass through the
  CLI, over RC's deadline tie (`m13a_create_flag_min_lead`,
  `m13b_upgrade_flag_min_lead` carry the note); `--min-lead 0` is
  `Lead::from_days(0)`, zero in blocks and in seconds, and the CLI
  vectors use it, not the library vectors' `lead_blocks: 4_320` with
  `lead_seconds: 0`, which is inert only because those tests decide on
  the time axis (R0 r1 m-2); the hand-out print
  "earliest epoch the tool will hand out" shows the lead in force, in
  days, "(≥ 30 days)" or "(≥ 0 days)" (`m13a_create_print_earliest_epoch`,
  requoted; build item (9)); in the creator's kit notes `create` places
  the letters-distinct rule, the chosen-material cap and the §1a lines
  (secrets on no plate, plates stored apart) after the hand-out consents
  and before the every-kit lines, and the `--sibling` letter-collision
  lines after the parent-plate line and before the block table, with no
  other line inside that run (`m13a_create_kitnote_placement_creator_lines`;
  notes on `m13a_create_print_secrets_on_no_plate`,
  `m13a_create_print_chosen_cap`, `m13a_create_sibling_letter_reuse_warn`,
  `m13a_create_sibling_letter_only_warn`; build items (8), (11));
  `upgrade`'s sweep message fires for a (0, 0) deadline before the tip or
  less than `--min-lead` after it (not exactly `--min-lead` after, nor at
  the tip under `--min-lead 0`) and reads "every coin at (0, 0) is
  spendable by the heir path now, or from <date> for a deadline not yet
  past" (`m13b_upgrade_sweep_trigger_text`; note on
  `m13b_upgrade_print_00_deadlines_sweep`; build item (10)).
- **Typed `@j` beside stored seats (r52 M-4, `9c0dc44`; RC whole-diff
  m-1; FOLLOWUPS `mr-m13a-typed-at-j-beside-seats`):** every `create`
  print that names a seat prints the typed `@j` beside the stored `@i`,
  refusals and warnings included (the heir spend-today `(@i + …)`, the
  hot/cold "seat @a … seat @b", the hot-slot warnings, the plate lines).
  The library texts carry the stored numbering only (RC stage C), so
  `create` supplies the typed map, or the library errors gain an
  optional one (`m13a_create_seat_prints_typed_beside`).


### M14 — Core regtest end-to-end

- Grow `scripts/regtest-spend/` into a `bitcoind`-gated job: receive at
  (0,0) and (e,s); migrate to the **same slot** (I1: S′ = S, open rows to
  slot 0, `address` rerun at slot 0 only when it refuses the member as
  open); heir path after the deadline; an `older()` path; sweep with
  explicit locktime and sequence; `member --for-spend` JSON pinned;
  the §7a step texts at `a3897e5` (step (1) with `--min-lead`, the
  destination repeating the row's own consents, the short lock-up
  window's longest-lead rerun, an open row that switched off the hot
  path kept off slot 0, "has ended" as `current --slot S --lead M
  --min-lead M`).
  Core ≥ 25 (wsh), ≥ 26 (tr leaves); the spec's printed minimums are
  v24 for `wsh()` miniscript and v26 for `tr()` leaves (§7 `export`,
  checked in Core's release notes, §14). No M14 row changed at `5a12acd`.

**Built** (2026-10-01, base `e808d37`, spec `bb1c05b`) on the owner's
machine against Bitcoin Core v31.1.0 (official release, verified),
v30.99 and Core 25 (Bitcoin Satellite v0.2.4, the split-chain row):
the 28 rows in `crates/mr-cli/tests/m14_regtest.rs` (one regtest node
per test, skipped without `bitcoind`), the job
`scripts/regtest-spend/run.sh` (`MR_REQUIRE_BITCOIND=1`: never passes by
skipping), and one spec gap: no verb printed a card's seat fingerprints
for §7a's lost-device check, so `decode` now does (errata E49 (1), its
row `m14_decode_seat_fingerprints`; 29 M14 rows). CI runs the job:
the `regtest` job of `.github/workflows/ci.yml` on the self-hosted Linux
runner (Core 31.1, pinned SHA-256; FOLLOWUPS `mr-m14-regtest-in-ci`). The toolkit
manual's `mr` chapter is mnemonic-toolkit `3ea98af4`. Build log: TRACE
"M14 build log". **Closed** 2026-10-01 at `739351f`: whole-diff reviews
r1 (cloud and local) through r7, the last two GREEN with no blocking
finding; TRACE M14 29 of 29 by exact name; CI's `regtest` job green on
the self-hosted Linux runner.

### M15 — signet rehearsal (issue #2, needs Brian)

- The §7a recipes on Brian's signers on signet; the results close or
  narrow Q4 (`<M;N>`, max M), Q5 (per-member registrations) and Q13
  (pruned members, added waits, several seats on one device). Until then
  no signer route is called proven. The rehearsal includes the spec's
  line for each seat held by a non-English seed.

## 4. Test-vector corpus (the Go port's contract)

- `crates/mr-codec/tests/vectors/`, one file family per vector
  (`<name>.card.txt`, `<name>.json` with decoded fields, members,
  addresses, ids, and for negative vectors the expected refusal text),
  plus a manifest tracing each vector to TRACE rows.
- Generated by the hidden `mr vectors --out DIR` (D12); the drift gate
  regenerates into a tempdir and `diff -r`s the committed tree.
- D6 tags. **v0.1.0** requires no `Q1` or `Q11` tag. The spec PR 28
  build drops every `Q1` tag (Q1 closed by the owner, 2026-10-04) and
  retires `Question::Q1`. RB drops every
  layout `Q11` tag (Q11 is closed by the owner's ruling, chunk version
  15), and its `--no-fingerprints` lever sub-item is ruled too (owner,
  2026-09-29 05:37), so no vector carries `Q11`. The spec PR 34/35
  build drops every `Q35` tag and the corpus README notice (Q35 closed,
  spec PR 35: the purpose number 270028 is on the card), so no vector
  carries a tag.
- Size figures are the spec's own since spec PR 35 (the header's
  purpose number is 27 bits).

## 5. Open items and what they gate

| Item | Status | Gates |
|---|---|---|
| Q1 header layout, set-id hash, card vectors | **closed** by owner ruling (2026-10-04 15:11 UTC, "Keep both"; spec PR 28, `f571f5f`): the 3-bit version at 0 and the 64-bit `"mr1/set"` SHA-256 set id, the build's values; built in the spec PR 28 build (constants normative, `Q1` tags and `Question::Q1` retired) | nothing |
| Q11 row layout, preset ids, chunk layout | **closed** by owner ruling (2026-09-29 05:11; `agent-reports/Q11-fable-recommendation.md`), folded by spec PR 6 (`e69c7f1`, §3 *Chunked form*): the build's layout, except chunk version 15 (`1111`) and card version 7 reserved, never written (couples to Q1); cap 64 chunks × 45 bytes; decode step (0) and the set-rule order. Its sub-item, the capacity refusal naming `--no-fingerprints` as a lever beside the slot table (a *default*, r47 I-1, r48 m2/m3), is **ruled** as the default (owner, 2026-09-29 05:37, "Also suggest it"; FOLLOWUPS `mr-q11-no-fingerprints-lever`) | RB stage B (items (1)-(9)); nothing else (the two M13a/M13b capacity-print rows are ungated) |
| Q35 Pr number | **closed** by owner ruling (2026-10-05, spec PR 35): the purpose number 270028 (`layout::PURPOSE_NUMBER`), on the card; built in the spec PR 34/35 build (D6, D7, D13) | nothing |
| Q17 unadmitted md-codec split | decided | P0 |
| Q20 ms1 framing | **closed** in the spec (`a3897e5`): framing confirmed, the four gaps taken as D8's defaults, plus the non-English consent `--accept-seed-language <n>` and `--seed-language <n>=<lang>` (*defaults*, decided) | nothing: no TRACE row carries Q20 |
| Q25 hot-child floor | **closed**: owner ruling "Keep all" with every consequence (folded at `eb21af5`); §5c's r23 M6 scope stays *open* outside it | nothing: the 72 rows lost the gate at `5a12acd` |
| Errata E29-E34 | **folded** by spec PR 5 (merged at `eef1a62`); E31 amended ("under" closed), E32 folded as a decode rule | RB (§3 RB, §15) |
| Errata E35-E37 | open, for the spec thread (E35, E36 from the RA build, E36 part 2 restated; E37 from the RB re-anchor) | RB's defaults: E35's two-note lead; E36's library inputs; E37's two-pass heir order |
| Errata E38-E42 | open, for the spec thread (from the RB build: E38 the empty-slicing chunk set, E39 the spend-today refusal's key set, E40 the hot/cold single-key and same-seat reading, E41 vector seats are stored seats, E42 the fingerprint-disputed plate on a shared path and in bindings) | RB's readings, pinned by their tests |
| Errata E30-E34 at `5a12acd` (history) | were open; now folded (row above) | E30: RA stage A's order-check placement (default recorded); E31: RA stage B/D's tie and rate reading ("within" closed, "under" strict; default recorded); E32: decided "refuse" (owner, 2026-09-29): stage E retired, `m13a_create_repeated_placeholder_refused` (formerly `…_warn`), §7 presets to say so; E33: print rounding, hours under a day (default recorded); E34: a seeded or plated seat with no known fingerprint does not count toward registrability (default recorded) |
| Q4, Q5, Q13 signers | **closed** for Coldcard Mk5 EDGE 6.6.1X by the M15 signet rehearsal (2026-10-06, `agent-reports/SPENDTEST-m15-signet.md`): Q4 `<M;N>` and name-aware signing, Q5 per-member registration and capacity (30 wallets, no coded limit), Q13 pruned / added wait / two seats; Jade not rehearsed (FOLLOWUPS `mr-m15-jade-rehearsal`) | "signer route proven" claims beyond Coldcard Mk5 EDGE |
| Q28 successor mode | deferred | v1.0 |
| Q7 SLIP-0173 | needs go-ahead | nothing in code |

Proposal for Q1 and Q11: once M4, M5 and M8 are GREEN with provisional
values, this thread measures each candidate layout's bit cost on the
spec's vectors and posts the numbers on PR #1, so Brian decides from
numbers.

## 6. Process gates

1. R0 loop on this plan until 0 Critical / 0 Important; reports in
   `design/agent-reports/R0-mr-v0_1-plan-rN.md`.
2. Spec head: **the plan is frozen at M15** (see the status at the top).
   No phase text is re-anchored to a new spec head. Since spec PR 36, a
   spec change reaches the build through the records the status names:
   the spec's "Build impact" notes, the errata E-entries and TRACE rows;
   the spec thread's numbered build-impact notes from spec PR 58 on (where
   written); the FOLLOWUPS `owed-to-build` lines the audit's rule adds
   from 2026-10-06 (closed by their GREEN commits); and the allowlist
   entries a spec PR adds for the TRACE rows it strands. TRACE's quotes are checked
   against the current spec with `python3 scripts/trace-quote-check.py`,
   in CI's `trace` workflow too (a new miss, a stale allowlist entry or an
   unreadable quote fails it; the known misses are in
   `scripts/trace-quote-allowlist.txt`: only a PR that changes quoted
   spec text adds entries, for the rows it strands; a PR that writes or
   changes TRACE rows fixes their quotes and drops their entries). The RA, RB
   and RC re-anchors (§14-§16, to `5a12acd`, `e69c7f1`, `90ce628` and
   `9c0dc44`) are history.
3. Per phase: re-validate spec head and baseline; one implementer in a
   worktree (never under `/tmp`); TDD; rows in the same commit.
4. After each phase: a mandatory whole-diff adversarial review
   (`agent-reports/whole-diff-mr-<phase>.md`), folds in
   `FOLD-mr-<phase>.md`.
5. External protocol facts (BIP-39, BIP-85, BIP-93 BCH, BIP-388, Core
   RPC semantics) are checked against their authoritative source text.
6. nextest everywhere (`cargo test --locked --workspace` only where
   nextest is not installed, and the phase-close record says which ran);
   the regtest job and vector generation run in parallel where
   independent.
7. **Phase close** (every phase from RB on): `cargo nextest run
   --locked` (full count quoted), `cargo test --locked --doc`, `cargo fmt
   --check`, `cargo clippy --locked --all-targets -- -D warnings`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
   --document-private-items --all-features` (CI's doc job; RA's gates
   missed two `invalid-html-tag` errors in private docs, fixed in
   `c66c037` and `d3ed896`), `bash ci/repro/vendor-freshness.sh`, and the
   phase's TRACE rows by exact name (`-E 'test(/(^|::)<row>$/)'`; since
   the one-binary-per-crate change a test is named `<file>::<row>`, see
   CLAUDE.md) with the matched count quoted against TRACE. A short or empty count is a FAIL.
   From M14 on, the nextest run and the TRACE count also run the 28
   `#[ignore]`d Core rows: `--run-ignored all` with
   `MR_BITCOIN_BIN=<a verified Core ≥ 26 bin directory>
   MR_REQUIRE_BITCOIND=1` (or `scripts/regtest-spend/run.sh` beside
   them). Without them the rows are reported ignored, and the exact-name
   count of M14 is 1 (review M14 m-1 and the local run's I-5).

## 7. R0 r1 fold map

| Finding | Fold |
|---|---|
| I1 stale line numbers | citations by section + phrase; line numbers only in TRACE, pinned to its head; §6 step 2 |
| I2 D4 heavy | D4 now `descriptor_from_text` with substituted keys; no md-cli move |
| I3 Liana key unreachable | D11: mr derives it; P0 drops the Liana change |
| I4 ordering | new order M3 walk → M4 header → M5 rows → M6 checklist → M9 guardrails → M10 kits; table "Needs" column |
| I5 Pr provisional | D6 adds Q35; D7 states the mainnet default and refusal; §4 release rule |
| I6 traceability | `design/TRACE_mr_v0_1.md`; RED rows = TRACE rows; M1 flag-coverage test; named surfaces added to M6, M10-M13 |
| Minor M1 / M2 exit codes, separators | D9, D10 marked *default* |
| M3 P0 over-scoped | P0 is `split_unadmitted` only |
| M4 `--try-seatings` | K! with K = 4 default, raisable (M10) |
| M5 divergent bit, rounds seat ≥ n | M6 |
| M6 digest vectors | Q1-provisional (M7); Q1 closed 2026-10-04 |
| M7 Q11 order | D6 says a parser change |
| M8 vendoring git sources | D2 |
| M9 P0 process, version | P0 its own plan; patch 0.48.4; md-cli re-pin |
| M10 Q20 | D8: recon done, framing confirmed, 4 gaps defaulted |
| M11 C1 details | M10 |
| M12 I1 prints | M11 golden rows |
| M13 manual | in v0.1 alongside M11-M13 |
| N1 §8 quote | D1 |
| N2 `mr vectors` | D12 |
| N3 repair indexing | M2 |
| N4 `derive_address` method | §1 |

## 8. R0 r2 fold map

| Finding | Fold |
|---|---|
| I1 Liana key via `derive_address` | §1 carve-out; D11 `render_member` is the only route; M3 RED rows for c ≥ 2 and a removed leaf; TRACE rows `m3_render_liana_*` |
| I2 M10 split forward deps; TRACE untagged | hot-seat test and BIP-85 moved to M10a; TRACE re-tagged M10a/M10b and M13a/M13b with prefixes |
| m1 repeated `@j` | D4 lexer refuses it |
| m2 Liana text; lexer phase | D4; M3 builds the lexer |
| m3 generator phase | M1 |
| m5 Kind labels | left; the Kind column is advisory, verb-level refusals are fixed when TRACE is re-anchored |
| m6 P0 rationale | §1 (Cargo semver) |
| m7 ms-codec | D8: crates.io 0.9, bip39 `all-languages`, rows stay gated |
| m8 exit codes | D9 follows md-cli |
| m9 spec file on branch | §6 step 2 names PR #1 as the source; this branch's copy of the spec is master's older one and is not normative (it is replaced when PR #1 merges) |
| m10 Pr value | D13 |
| m11 D12 lint claim | D12 softened |
| Nits | folded where they touched text above |

## 9. R0 r3 fold map

| Finding | Fold |
|---|---|
| I1 a/b forward deps | base hot-child search and its vectors to M10a (floor 0); `upgrade` parity to M13b; every `--hot-on` row to M10b (also m2) |
| m1 create prints in M13b | left to the re-anchor pass, where row kinds are re-checked |
| m3 per-verb Liana rows | M11 bullet; M14 `deriveaddresses` check |
| m4 r2 m4 | left to the re-anchor pass (payload-needing vector halves move to M6) |
| m5 Needs column | table updated |
| m6 repeated `@j` row | TRACE `m3_lexer_repeated_placeholder_refused` |
| m7 counts | plan says 1,014; TRACE notes its counts are recomputed at re-anchor |
| m8 spec copy on branch | §8 m9 wording corrected |
| m9 Mnem language map | D8 (a) |
| Nits | D9 usage-error definition; Q25 row gates M10b |

## 10. R0 r4 fold map

| Finding | Fold |
|---|---|
| I1 two `--hot-on` rows in M10a | moved to M10b (`m10b_hoton_parent_mismatch_refused`, `m10b_kitnote_device_sets`) |
| m1 Q25 under-reported | §2 and §5 |
| m2 mandatory history input | M10 text: the search API takes history inputs from the start |
| m3 rows with a later half | left to the re-anchor pass (split each such row at the phase boundary) |
| m4 per-verb Liana rows | TRACE rows in M11, M12, M14; M11 bullet corrected |
| m5 D4 shape only | D4 |
| m6 counts, prefixes | counts updated; stale prefix fixed |
| n1 Mnem names | D8 (a) by name |
| n2 stale spec copy | noted in §8; the branch copy goes away when PR #1 merges |
| n3 blank line | fixed |

## 11. Re-anchor to spec `a3897e5`

| Item | Result |
|---|---|
| Spec move `764aba8` → `a3897e5` (r31-r34 folds, Q20 closed) | every TRACE line re-located and quote-checked by script; 84 rows added, none removed; 1,102 rows (M10a 191, M10b 48, M13a 163, M13b 83) |
| §9 m1 (r3 m1) | the four M13b `create` rows are M13a |
| §9 m4, §10 m3 | rows split at the phase boundary: F-217 and 16-zero-string payload halves to M6, the card-string vector split M2/M6, `export` halves of the r20 I1 and r21 I3 vectors to M12, the r20 I1 reservation print to M13a, the r24 M1 `upgrade` run to M13b; three M11 rows that named a `create` print now point at the M13a rows |
| §8 m5 (r2 m5) | 35 verb-level refusals relabelled D → P; the TRACE's P definition covers a verb refusal on a decodable card |
| Q20 | gate removed from all nine rows; the new consent rows are ungated (D8, §5) |


## 12. R0 r5 fold map

| Finding | Fold |
|---|---|
| m1 M3, M4 also moved | re-review before dispatch covers M3 and M4 too (§6 step 2 list) |
| m2 keyed-card vectors before `upgrade` | the keyed test cards of M10a-M12 are built through the M4/M6 encoders; M13b asserts `upgrade` produces a byte-identical card |
| m3 bip39 names | §1; the mapping test pins all ten bytes |
| m4 bip39 parsers | §1: mr builds its own matcher |
| m5 `--try-seatings` phase | enumeration logic lives in M10a as a library function; its CLI rows, including the keyed-seat exclusions, close in M12 |
| m6 prints shared by `upgrade` | M13b asserts each shared closing print (keep old extra plates, per-seed rehearsal line, keyed and non-English lines) explicitly, not only via parity |
| n1 nextest prefix overlap | phase-close counts use exact names (`-E 'test(/(^|::)name$/)'` per TRACE row, generated from TRACE) rather than prefixes |
| n2 bip39 version | §1 pins `=2.2.2` |

## 13. M3 whole-diff fold

Review: `agent-reports/whole-diff-mr-M3.md` (NOT GREEN: 0C/3I/7M/4N), all
findings folded on `m3-eval`. Tests are in `crates/mr-codec/tests/m3_fold.rs`
unless named otherwise; TRACE rows in "Added by the M3 whole-diff review
fold". Spec errata and interpretations the phase surfaced:
`design/SPEC_ERRATA_mr_v0_1.md`.

| Finding | Fold |
|---|---|
| I1 BIP-388 key info with parent fp 0 | `bip388_policy` takes per-card-key seated xpubs (seed or mk1 plate), checks each against the card (key and chain code, network, origin depth and child number, parent fp at depth 1) and carries it byte for byte; a key with none makes the policy `registrable == false` with `card_only` listed. `render_member` keeps fp-0 xpubs, documented as derivation-correct, not for registration. Rows `m3_render_policy_seated_xpubs_exact`, `m3_render_policy_card_only_not_registrable`, `m3_render_policy_seated_xpub_mismatch_refused`; wiring M10a (seating keeps full xpubs) and M11 (`m11_member_policy_signer_exact_xpubs`); FOLLOWUPS `mr-bip388-seated-xpubs` |
| I2 policy ignores OriginPathOverrides | key origins from md-codec `expand_per_at_n`, the descriptor route's resolution; row `m3_render_policy_origin_matches_descriptor` (override card included) |
| I3 invalid member renders; `to_md1` writes/saturates | `renderable_tree` guards `render_member`, `bip388_policy`, `member_md1` (`InvalidMember`); `to_md1` and the renderer refuse an out-of-range lock (`LockOutOfRange`); an invalid member has no tree and display-only script text. Rows `m3_render_invalid_member_refused`, `m3_render_lock_out_of_range_refused` (500,000,000 crossing); corpus `m3_render_vec_invalid_member` |
| m1 zero delta panics | refused at construction (`DeltaZero`); `m3_eval_zero_delta_refused` |
| m2 `@j ≥ 2³¹` panics | lexer refuses j ≥ 32 (`MAX_KEYS`, spec §3 "0 … 31"); `m3_lexer_placeholder_range_refused` |
| m3 source scan misses mr-cli | scans every workspace crate's `src/` recursively (`m3_eval_liana_never_md_codec_builder`; checked against a planted mr-cli violation) |
| m4 key-path-only `tr(NUMS\|liana)` renders | refused by every output route (`UnspendableKeyPathOnly`); evaluator unchanged (M9 row check); `m3_render_keypath_only_unspendable_refused`; corpus `m3_render_vec_keypath_only_unspendable` |
| m5 corpus `valid` ambiguous | members carry `locks_in_range` and `row_check: "deferred-M9"`; corpus regenerated; `m3_corpus_member_fields_unambiguous` |
| m6 property test narrow | counted `TestRunner` on an axis with both deltas and anchors; asserts ≥ 20% exercised, ≥ 10% non-identity, ≥ 5 add-deadline-time, ≥ 1 invalid (each refused by `render_member`) |
| m7 errata unrecorded | `design/SPEC_ERRATA_mr_v0_1.md` |
| n1 andor Y typing swallowed | error propagated; legacy `Check(PkK\|PkH)` renders as the bare key, as md-codec does; `m3_eval_removal_typing_error_propagates` |
| n2 `deadline()` unchecked | checked arithmetic; `m3_eval_deadline_checked` |
| n3 leading zeros in ops | refused (and a signed zero, a sign on an unsigned argument); `m3_eval_op_text_canonical` |
| n4 duplicate given keys | `DuplicateKey`; `m3_lexer_duplicate_given_keys_refused` |

### M3 whole-diff review r2

Review: `agent-reports/whole-diff-mr-M3-r2.md` (NOT GREEN: 0C/1I/3M/3N),
all findings folded on `m3-eval`. Tests in `crates/mr-codec/tests/m3_fold.rs`.

| Finding | Fold |
|---|---|
| I-1 `--no-fingerprints` card registrable | seats are `Seat { xpub, master_fingerprint }`; a used key with no fingerprint from the card or the seat is card-only (not registrable); a seat fingerprint must match the card's, and supplies the origin on a card without one (checked as the parent fp at depth 1). `m3_render_policy_no_fingerprint_card`; M11 row `m11_member_policy_signer_exact_xpubs` extended to a `--no-fingerprints` card |
| m-1 `registrable` advisory | `Bip388Policy` fields private; `for_registration()` refuses (`NotRegistrable`, naming the keys), `display_only()` for inspection; corpus writer uses them. `m3_render_policy_registration_accessor` |
| m-2 empty-origin seat unchecked | BIP-32 master form required (depth 0, child 0, parent fp 0). `m3_render_policy_seated_empty_origin_master_form` |
| m-3 dropped key's seat unchecked | every seat validated before the policy is built. `m3_render_policy_seated_dropped_key_validated` |
| n-1 `synthetic_key` panics | returns `PlaceholderSyntax` for j ≥ 32. `m3_lexer_synthetic_key_range` |
| n-2 TRACE quote span | `m3_corpus_member_fields_unambiguous` now quotes "(template → ordered unit list → per-row" at L2679 |
| n-3 E3 citation | errata E3 cites L2512-L2513 |

### M4 whole-diff fold

Review `agent-reports/whole-diff-mr-M4.md` (GREEN: 0C/0I/4M/3N), all folded on `m4-header`: exact reserved-flag text (m-1), errata E9 and `m4_hdr_bundle_identical_children_repeat_first` (m-2), header docs name the two M6 flag rules (m-3), a refusal vector per M4 refusal (m-4, `m4_hdr_corpus_refusal_kinds`), the M4 bullet above (n-1), a raw fuzz source (n-2) and a fixed proptest seed (n-3).

### M5 whole-diff fold

Review `agent-reports/whole-diff-mr-M5.md` (0C/1I/3M/4N), all folded on `m5-rows`: `Evaluator::from_walk` refuses a no-path row per slot and derives every other slot (I1, `m5_row_no_path_slot_recovery`), the persistence follow-up closed invalid (m1), E17/E18 recommend clarifying spec folds (m2), the M6 refusal order pinned above (m3), and the nits: the partial-root vectors, the header refusing `none` with S != 1, a vector per missing-target sub-rule, and the zero-argument spelling documented (n1-n4).

### M5 whole-diff fold r2

Review `agent-reports/whole-diff-mr-M5-r2.md` (GREEN, 1 Minor, 1 Nit), folded on `m5-rows`: M6's epoch-0 check skips a slot with `slot_refusal` set (m1; the M6 bullet above, FOLLOWUPS `mr-m6-rows-resolve`, TRACE `m6_pay_no_path_slot_card_decodes`), and the preset S mismatch text names no template (n1, `m5_row_preset_s_mismatch_text`).

### M6 whole-diff fold

Review `agent-reports/whole-diff-mr-M6.md` (NOT GREEN: 0C/1I/4M/3N), all folded on `m6-payload` with the coordinator's rulings:

| Finding | Fold |
|---|---|
| I1 E21 refuses legacy `Check(pk)` on a false premise | owner ruling: admit. `LegacyCheckKey` removed; md-codec's unadmitted re-serialisation keeps the shape, so it is P, and §7 `upgrade` embeds it with the ids unchanged. `create` never writes it (template parser's canonical route); `upgrade` must not normalise (`mr-m13b-legacy-check-normalise` closed invalid). E21 rewritten; `m6_pay_legacy_check_admitted` (render and ids match the md1 it came from), `m6_pay_create_writes_bare_keys`; vector `m6_pay_vec_legacy_check_admitted` |
| m1 one-fingerprint same-letter reading untested | pair added to `m6_pay_same_letter_paths_refused` |
| m2 chunked entry takes symbols | `PayloadForm::Chunked` documented as a stop-gap; `mr-m8-chunked-payload-form` says M8 adds a bit-level entry point and regenerates the five unframed chunked vectors |
| m3 `encode_card` applies no mint policy | doc sentence; FOLLOWUPS `mr-m13a-create-mints-admitting` (TRACE `m13a_create_mints_admitting` exists); the scan is an allow-list (`mint_refusal`, `mint_check`) |
| m4 vector bits have no oracle | `m6_pay_committed_pplus_oracle` checks the committed Q35 vectors' `p_bits`, `p_plus_bits` and md1 (0, 0) bits from the files on disk |
| n1 refusal-order gaps | walks from each vector's own P; `m6_pay_vec_refusal_order_seats` pins seats before the template |
| n2 cap boundary | `card::check_total_bits`; `m6_pay_total_bits_boundary` (20,480 accepted, 20,481 refused, P and P⁺) |
| n3 textual scan | identifier-level, workspace-wide, alias/glob/crate-alias aware, self-checked on planted text |

### M6 whole-diff fold r2

Review `agent-reports/whole-diff-mr-M6-r2.md` (GREEN, 1 Minor, 2 Nits), folded on `m6-payload`: the scan counts md-codec's root `split` re-export and `use md_codec::{…split…}` imports (m1); the planted self-check runs the real scan with its allow-list, and a rename of an admitting encoder is refused wherever it is declared (n1); E21 records that a legacy-shape and a bare-key card of one wallet have different policy ids and, from M7, set ids (n2).

### M7 whole-diff fold

Review `agent-reports/whole-diff-mr-M7.md` (GREEN: 0C/0I/1M/3N), all folded on `m7-identity`:
- Minor-1: the vector `m7_id_vec_bundle_self_ref_order_seat_paths` pins the self-reference before the same-letter paths within step 3. Swapping the two checks now fails `m7_id_bundle_self_ref_refused`.
- n1: the payload-order vector's self-reference is asserted against the oracle.
- n2: `SetIdHash::TaggedSha256` is now `PrefixedSha256`. It is SHA-256 with a byte prefix, not BIP-340 tagged hashing; E24, this plan and FOLLOWUPS say so.
- n3: E24 says that H′ is self-delimiting only under the set id's own grammar, and that H′ must not be parsed with the card's grammar.

### M8 implementation

Branch `m8-chunks` (RED `7a48fb7`, GREEN `9a2ad7e`). What moved against this plan:
- The chunk layout is a default, recorded as errata E25 (Q11-provisional): md-codec's header widths, a chunk-set id bound to the content (so repair checks it without decoding the card), and an exact chunked pad (0-7 bits, one value per card) rather than any count up to 7.
- A count of 1 is refused: one string is always a single-string card. `repair::repair_card` dispatches on the string count as `md repair` does. The CLI wiring moves to M11 (FOLLOWUPS `mr-m11-cli-chunked-cards`).
- Earlier vectors: the five unframed chunked M6 vectors and `m7_id_vec_chunked_form` are regenerated as framed chunk sets, with unchanged decode results. `m6_pay_vec_total_bits_cap_refused` now uses the smallest over-cap card, because the old one needed about 100 chunks (the layout's maximum is 64).

### M8 whole-diff fold

Review `agent-reports/whole-diff-mr-M8.md` (GREEN: 0C/0I/4M/6N), all folded on `m8-chunks` (RED `b89349a`, GREEN `3e09476`). Where a finding was a Q11 owner question, the coordinator's default is applied and recorded in E25 as Q11-provisional, for the owner to overrule when Q11 closes:
- m1: the 64 × 45 bytes stay. E25 records the 2,880-byte bound on a card's content; `create` and `upgrade` must refuse an unwritable card up front (FOLLOWUPS `mr-m13-card-capacity`; new M13a TRACE row `m13a_create_card_over_capacity_refused`). The bound is one of the Q11 cost numbers for the owner (§5).
- m2: the wire layout is unchanged. `chunked::decode_strings` names a lone chunk ("chunk i of n … supply all n chunks") and separate single-string cards on refusal, each with a test and a vector. Reserving chunk-marker bits is left to Q11 (E25).
- m3: E25 ties the slice formula to chunk version 0; any change needs a version bump.
- m4: vectors for a mixed-case string inside a set (refused, M2's rule) and an upper-case chunk among lower-case ones (accepted).
- n1: the dead branch in `m8_chunk_repair_atomic` is gone. n2: `m6_pay_single_pad_0to4` checks the pad against the M8 test oracle. n3: `ChunkHeader::write` refuses a bad count with `ChunkCountRange`. n4: `decode_card_symbols` and `decode_payload_run` refuse the chunked form (`ChunkedFormNeedsBits`). n5: E25 notes that md-codec refuses chunk version 0. n6: `oracle_content` builds header bits with `m4_common::Raw`.

### M9 implementation

Branch `m9-guards` (RED `a921954`, GREEN `dc0d44d`). What moved against this plan:
- **Defaults** are recorded in errata E26:
  - the path correspondence and the `thresh` collapse;
  - where the hand-out range ends;
  - the supremum and infimum convention for deposit bounds;
  - the open print's reason and date;
  - the unmarked hand-out reorder warning;
  - the lock-up window's axis and safe gap;
  - the per-lock far-lock delay;
  - e_hi's caps;
  - the set end at D_k(E_s);
  - the reference tip of the consent-bit warning;
  - the epoch cap.
- **Spec figures that differ from what the rules compute** are recorded for the owner in E26: 114 against 102 days, "about 109" against 116.75 vB, and `set-wait:1008` for 100,800. The tip anchors are E27.
- **The anchors are not verified against a node** (FOLLOWUPS `mr-tip-anchor-refresh`; the whole-diff review later verified them).
- **`paths::tree_paths`** gained an `opened` argument, so a row's `open` on an `older()` is told apart from a template lock.
- **The monotone property test** draws only paths on one kind of conversion. Under the literal rates, a path that keeps a height deadline on the time axis is earlier at the member than at slot 0 (E26; superseded by the whole-diff fold, E28).
- **One earlier-phase-owned change:** `m9_props.rs` (M9's own RED test) runs 1,000 cases and its positive control 4,000. At 600 its unchanged floors were not met, because more random rows are rejected than the RED run could observe. Earlier phases' tests and vectors are unchanged. The manifest only gains the nine M9 entries.
- **`writer_table` is stricter.** Its docs say so, and every M5-M8 test still passes, including the M5 property floor.

### M9 whole-diff fold

Review `agent-reports/whole-diff-mr-M9.md` (NOT GREEN: 0C/2I/5M/6N), all folded on `m9-guards` (RED `23c7fe8`, GREEN `1a6b7ee`). Both Importants are owner questions on the spec: the coordinator's default is applied and recorded in errata E28 as "owner to confirm", and FOLLOWUPS `mr-spec-fold-m9-owner-rulings` carries both to the spec thread.
- I1 (rates): an absolute height converts at 600 s on both sides; a lock both paths share compares exactly (`paths::opening_against`); the 9/11-minute bias stays on changed relative block waits. The far-lock shift's j·Δ of a height still counts at 660 s (E28). The monotone property holds as stated again, and `m9_props` draws the full pool. This supersedes the M9 implementation's narrowing above. (Superseded in turn by the r2 fold's common-rate rule below.)
- I2 (`thresh` cost): each satisfying subset is costed (`paths::subset_paths`) and a path reports its largest; the `max_weight_to_satisfy()` self-check runs only for `thresh`-free members. New vector `m9_cost_vec_thresh`.
- m1 the consented hand-out prints every earlier path; m2 `Evaluator::try_first_receivable_epoch` with `Error::TipLeadOverflow` (an M3 file); m3 `m9_corpus_committed`; m4 the transposed vector's fourth case is `TRANSPOSED_WAIT` `to-wait:1 keep`; m5 the identifier-level clock scan over sources, build scripts, manifests and the lock file.
- n1 `FarPath::leaves`; n2 E26's 114-day wording; n3 the path bound in E26 and its refusal text; n4 the height-axis rounding in E26; n5 the TRACE note; n6 the clamped duplicate-row check.
- The review verified the E27 anchors; `mr-tip-anchor-refresh` stays open only for the release-time refresh.
- Vectors: `m9_guard_vec_transposed_units` and `m9_guard_vec_ownwallet_exact_decision` changed, `m9_cost_vec_thresh` is new; every pre-M9 vector is byte-identical.

### M9 whole-diff fold r2

Review `agent-reports/whole-diff-mr-M9-r2.md` (NOT GREEN: 0C/1I/1M/1N), all folded on `m9-guards` (RED `d74d4dc`, GREEN `79cd90e`).
- I1-r2: r1's rate default (heights at 600 s, shared locks exact) hid real early openings and reorders (the review's probes A-C). Replaced by the common-rate rule (E28 §1, owner to confirm): the open test, the reorder's member order, the far-lock delays and the consented print take every block conversion on both sides at one rate ρ and hold when they hold for some ρ in [540, 660] s, decided exactly over pieces affine in (t, ρ) (`paths::Piece`, `span`, `max_gap`). `paths::opening_against` is gone and `lock_opening` is per-side again (the lock-up window and dates). The far-lock j·Δ stays at 660 s, the slot-0 order at 600 s and the threshold at 2,016 · 660 s. The literal per-side reading is the fallback if the owner rejects the rule.
- m1-r2: `cost::thresh_backstop`, within 73 WU either way for a member with a `thresh` (made one-sided by fold r3 below).
- n1-r2: a tap path's signatures are offered to the planner in its own leaf only.
- Vectors: none changed.

### M9 whole-diff fold r3

Review `agent-reports/whole-diff-mr-M9-r3.md` (NOT GREEN: 0C/1I/2M/1N; the common-rate rule and per-leaf costing confirmed), all folded on `m9-guards` (RED `45a905c`, GREEN `a77154b`).
- I1-r3: `cost::thresh_backstop` is one-sided: the largest path may not exceed 164 + `max_weight_to_satisfy()` by more than 73 WU, and there is no lower bound, since that function overestimates a `thresh` by about a signature per multisig sub or nesting level. The review's four shapes now cost (E28 §2).
- m1-r3: a subset with no non-malleable satisfaction is `Error::CostUnsignable`, which names the path and says a standard signer could not sign it either (E28 §2).
- m2-r3: no code change; E28 §1 records keeping the threshold and the far-lock shift at 660 s as the recommended default.
- n1-r3: E28 §1 points to §6 L4419 for the slot-0 order at 600 s.
- Vectors: none changed.

### M10a implementation

Branch `m10a-seats`, in four TDD stages:

| Stage | Content | RED | GREEN | Rows |
|---|---|---|---|---|
| A | seeds, letters, `--word1`, BIP-85 | `dd5f191` | `0eb1992` | 35 |
| B | the hot seat, the hot-child search, the guardrails | `48e376f` | `3b67b83` | 24 |
| C | mk1 plates, stubs, §4's rule, seating precedence | `9c69313` | `e9fc3b6` | 59 |
| D | kits by role, extra plates, the hot parent, kit notes | `3484e15` | `76a2760` | 73 |

All 191 TRACE rows pass under their exact names, and the workspace passes
603 tests. What moved against this plan:

- **Library only.** Every CLI flag the M10a bullets imply is left to
  M11-M13, as the brief asks (FOLLOWUPS `mr-m11-m13-seeds-kits-wiring`).
  So are the role table print, the `mk encode` commands and the second
  passphrase prompt for a hot parent that fills no seat.
- **Defaults** are recorded in errata E29.
  - Seeds: the word matcher and the refusal texts.
  - Stubs: their refusal scope by verb.
  - Seating: the per-verb set-aside and refusal rules.
  - Kits: the role grammar, one creator, the refusal order, the
    extra-plate texts, the spend-today test over signer paths, the kit
    notes, and the no-cold-owner-key texts.
- **`paths.rs` gained `member_subset_paths` and `signer_paths`.** A
  collapsed `thresh` or multi path carries the union of its subsets'
  keys, so "the keys a kit holds satisfy a path" needs each signing
  subset. Guardrails and costing are unchanged.
- **One earlier-phase test changed.** M6's bundle-child map `[0,10,1]` now
  asserts the M10a decode refusal. FOLLOWUPS
  `mr-m10a-hot-bundle-child-decode` is resolved.
- **`mr-bip388-seated-xpubs` is resolved for M10a.** Seating keeps full
  xpubs and master fingerprints, and `Seating::render_seats` feeds
  `bip388_policy`.
- **M10b is untouched.** The floor and history are left to it. The
  hot-child search takes an empty `HotHistory`.
- **External facts** (BIP-39, BIP-85, BIP-93, the wordlists, Trezor's
  vectors and mk-cli 0.12.1's stub rule) are recorded with their hashes
  in `agent-reports/m10a-external-facts.md`.

### M10a whole-diff fold

Two reviews, `agent-reports/whole-diff-mr-M10a-AB.md` (stages A and B:
1 Important, 7 Minor, 4 Nit) and `whole-diff-mr-M10a-CD.md` (stages C and
D: 3 Important, 6 Minor, 4 Nit), folded on `m10a-seats`: reports
`ce2e6cd`, RED `8dc416d`, GREEN `671e7a2`, then the docs.

| Finding | Fold |
|---|---|
| CD I-1 | a `thresh` groups by keys when multis are split: a multi child keeps one signer path per k-subset (heir, survivability, cold-key tests) |
| CD I-2 | `signer_paths` refuses on C(n, k) > `MAX_PATHS` before building any subset |
| CD I-3 | (a0) takes the plate the §4 rule places at a keyed seat on a shared path (the card's key, or the seat's fingerprint) |
| CD m-1, m-2 | `Seating::check_try_seatings`; `check_bound` stops once K! reaches the count; the enumerator is M12's (FOLLOWUPS, TRACE `m12_export_try_seatings_bound_first`) |
| CD m-3 | `check_bindings` refuses a key or seat out of range and a key bound twice (`BindingRefused`) |
| CD m-4 | the extras no longer need a seatless hot parent listed (E29 §4, owner to confirm) |
| CD m-5, n-1 | `plates::xpub_gap`: `seat_keys` uses the network and sets aside a plate whose xpub cannot be its path's; (a0) keeps the card's xpub; a plate fingerprint that differs from the card's takes the card's with a loud warning (E29 §3; `member --for-spend`'s refusal withdrawn by the r2 fold, below) |
| CD m-6 | `m10a_c1_independent_check`; TRACE says the vectors are pins |
| CD n-2, n-3, n-4 | `helper:` refused; `LetterInputs` `Debug` redacted; E29 names `hot::opens_soon` |
| AB I-1 | `first_free_from_16` refuses when every letter is taken and stops at `FREE_SEARCH_LIMIT` |
| AB M-1 | the `andor` assertions in `m10a_guard_same_seed` |
| AB M-2 | one sentence with two letters refused, reading and merge (E29 §1, owner to confirm) |
| AB M-3 | only a non-English `--seed-language` overrides the `0x00` refusal |
| AB M-4 | `--passphrase <letter>=` counts derived seeds (E29 §1, owner to confirm) |
| AB M-5 | a vector per stage A/B refusal kind; the replays assert completeness |
| AB M-6 | the secrets test covers a corrupted plate (no 8-character window) and more kinds |
| AB M-7 | `SeedSet::prints` `Zeroizing`; the "read as" line pre-sized; word 1 `Zeroizing` |
| AB N-1 … N-4 | `HotPlaceholderUnknown`; the `lists` doc; E29 §1 additions; the stage-B tagging note in TRACE |

M10a now has 208 TRACE rows (17 added) and M12 one more; the workspace
passes 620 tests. Twelve vectors are added; no earlier vector changed.
Three existing tests change, each for a finding (TRACE's M10a note).

### M10a whole-diff confirmation fold

The confirmation review `agent-reports/whole-diff-mr-M10a-r2.md` (0
Critical, 1 Important, 2 Minor, 2 Nit), folded on `m10a-seats`: reports
`8441780`, RED `e48a677`, GREEN `c25be8a`, then the docs.

| Finding | Fold |
|---|---|
| r2-I-1 | `member --for-spend` no longer refuses a plate whose fingerprint differs from the card's (spec §4 L2159, §5c L3448): it seats it by path with the card's fingerprint and the loud warning, as `export` does, and adds "not registrable: the policy is offered for display only for this seat". `Seating::fingerprint_disputed` records the seat; `Seating::bip388_policy` marks it (`Bip388Policy::disputed`), so `for_registration` refuses (`NotRegistrableFingerprint`). `PlateFingerprintDiffers` is removed (with its "not this seat's key" text, r2-n-2); E29 §3 no longer records a deviation |
| r2-m-1 | (d) does not fill a hot seat an undecided plate group holds; the children count as candidates' kin, not extra seeds |
| r2-m-2 | the `SeedMergeLetters` text offers giving only one input, or `--seed-language` for typed words; a `0x02` plate's list is fixed (E29 §1) |
| r2-n-1 | E29 §4's two `opens_soon` bullets merged |

M10a now has 212 TRACE rows (4 added; one row changes kind, P to W);
the workspace passes 625 tests (624 plus the doctest). One vector is
replaced (`m10a_refuse_plate_fingerprint_differs` by
`m10a_seat_vec_plate_fingerprint_differs`) and one refusal text changes
(`m10a_refuse_seeds_merge_letters`).

### M10a r3 confirmation fold

The confirmation review `agent-reports/whole-diff-mr-M10a-r3.md` (0
Critical, 1 Important, 2 Minor), folded on `m10a-seats`: reports
`df114e5`, RED `d22c689`, GREEN `ed187d2`, then the docs.

| Finding | Fold |
|---|---|
| r3-I-1 | the hot parents (d) leaves to an undecided plate group are kept in their own set (`kin`), read only by the extra-seed test, so (c) still seats them at their own cold seats (the r2 fold had put them among the candidates) |
| r3-m-1 | `render::Seat::disputed`: `render::bip388_policy` itself makes a used disputed seat display-only, so no route over `Seating::render_seats` registers it; `Bip388Policy::with_disputed` is removed |
| r3-m-2 | (a0) and (a) share `fingerprint_differs`: a plate with another origin fingerprint than the card's is a warning plus a disputed seat in the recovery verbs, and fails the §4 rule (conflicting fingerprint) elsewhere, per spec §4 at `a3897e5` and `eb21af5` (E29 §3) |

M10a now has 215 TRACE rows (3 added); the workspace passes 628 tests
(627 plus the doctest). No vector changed.

## 14. Re-anchor to spec `5a12acd`

The spec moved from `a3897e5` through `eb21af5` (errata E1-E28 and the
Q25 ruling, on master) to `5a12acd`, PR 4's head (r35-r38, the stress-2
minors, and the owner ruling "Require a flag" with its r39-r42 folds),
which merged at `6901ff0` and reached the build branch at `432b67e`.
The first target of this step was PR 4's `21a46be`; the PR moved to
`5a12acd` during the step and the anchor followed. If the spec moves
again, the diff from `5a12acd` is re-checked the same way before any
phase is dispatched.

| Item | Result |
|---|---|
| TRACE | re-anchored to `5a12acd` (its "Re-anchor log"): 1,264 active rows after the R0 r2 fold; 110 added (72 in M3-M10a, 38 in M11-M13b); 1 retired (`m11_member_forspend_network_warn`); 15 re-quoted; every quote re-checked at its line; the Q25-note gate gone from 72 rows; 195 flag rows |
| Merged phases | 16 rows change behaviour and 27 are confirmed (30 with the three added `thresh` rows): phase RA (§3), stages A-D, 114 names, with E held |
| Future phases | the per-phase notes in §3 (M10b, M11, M12, M13, M14) |
| Errata | E1-E28 folded (E10, E15 needed no change, E27 is release data); E29 partly superseded (§2's hot-path reading, §4's heir-test rate, the no-`--hot` note), the rest open; E30-E34 new (E34 at the R0 r1 fold) |
| Spec-thread impact lists | every item found in the body and traced, except "`--anchor-time` bounded" (r38 item 14), which adds no text beyond the existing `anchor_time` range rule; item 9 of the `eb21af5` list answered: the build's `m3_walk_vec_remove_in_or_d_x` uses an `or_i` X, not the spec's `andor`, and RA adds the spec's shape |

**External facts checked for this re-anchor** (against source text, not
the draft; 2026-09-29):

| Fact | Source | Result |
|---|---|---|
| Seat check of BIP 32 TV1's master: `sc:d3f5-7d6c-628c-99c4-1d6c`; key-first `547d2aa28e47a7ba3276…`, untagged `61d908f6202a0ef3da28…` | BIP 32 text (bitcoin/bips `bip-0032.mediawiki`, TV1 chain m xpub), decoded by a local base58check script; chain code re-derived from the seed by HMAC-SHA512("Bitcoin seed"); SHA-256 in Python | all three reproduced; chain code `873dff81…d508`, key `0339a360…85c2`, full digest `d3f57d6c628c99c41d6c4ecf…` |
| Extended public key versions: mainnet `0x0488B21E` (`xpub`), testnet `0x043587CF` (`tpub`); signet and regtest use the testnet version | BIP 32 "Serialization format"; Bitcoin Core `src/kernel/chainparams.cpp` (`EXT_PUBLIC_KEY` for main, testnet, testnet4, signet, regtest) | confirmed |
| BIP 388 numbers placeholders by first occurrence (`@0` first); a repeated placeholder needs disjoint `<M;N>` sets | `scripts/factcheck/sources/bip-0388.mediawiki` L195, L199 | confirmed |
| Ledger checks every key's version ("Wrong network?") and needs at least one internal key (`EC_REGISTER_WALLET_POLICY_HAS_NO_INTERNAL_KEY`); `MAX_N_KEYS_IN_WALLET_POLICY` = 15 | `LedgerHQ/app-bitcoin-new` `src/handler/register_wallet.c`, `src/common/wallet.h` (develop) | confirmed |
| BitBox02 compares only keys with its own root fingerprint (`is_our_key`); `MAX_KEYS` = 20 | `bitbox02-firmware` `src/rust/bitbox02-rust/src/hww/api/bitcoin/policies.rs` (master) | confirmed |
| Coldcard: `MAX_SIGNERS` = 15, `MAX_TR_SIGNERS` = 34; miniscript cap 20 on the `edge` branch | `Coldcard/ckcc-protocol` `ckcc/constants.py`; `Coldcard/firmware` `shared/descriptor.py` `validate()` at `158c8a772bf0` | confirmed |
| Core: `scantxoutset` etc. accept `wsh()` miniscript from 24.0.1 (#24148; 24.0 was never released), `tr()` miniscript leaves from 26.0 (#27255); `DEFAULT_KEYPOOL_SIZE` = 1000 | Core `doc/release-notes/release-notes-24.0.1.md`, `-26.0.md`; `src/wallet/scriptpubkeyman.h` | confirmed (the spec's "v24" is 24.0.1 in practice) |
| md-codec 0.48.4: path-less `pkh(@0)` → `m/44'/0'/0'`, `sh(wpkh(@0))` → `m/49'/0'/0'`; `is_supported_version` = {4, 8} (12 reserved); `write_varint` LP4-ext; `wrap_payload` caps 80 data symbols; Pubkeys TLV entry = chain code ‖ key; `xpub_from_tlv_bytes` builds mainnet, depth 0, parent 0, child 0 | `vendor/md-codec/src/{canonical_origin,header,varint,codex32,derive}.rs` | confirmed |

### RA R0 r1 fold map

R0 r1 (`agent-reports/R0-mr-RA-r1.md`, 2026-09-29): **NOT GREEN**, 1
Critical, 2 Important, 12 Minor, 8 Nit. Every finding is folded; where
the review offered two fixes, the one taken is named.

| Finding | Fold |
|---|---|
| **C-1** hot/cold test changes through `opens_soon`, untraced | Spec text checked: §5c's hot/cold test says "opening time is **under** the short-delay threshold (§6)"; the r36 N-4 list of one-sided tests at 660 s (heir test, hot-path warning, "key @i alone spends", template `older()` warning) does not name it, but §6's threshold is 2016 · ρ, and for a one-sided test "for some ρ" and "660 s" decide alike, so the rate is 660 s for path and threshold. **Fix taken: the hot/cold guard keeps its own strict predicate** ("under", as written; `opens_soon` takes the tie from its caller), not E31's closed tie; E31 is revised rather than a new erratum (the rate is a silence of the N-4 list, recorded there), and the template `older()` warning, also "under", goes back to strict: `m9_guard_template_short_older` moves from RA-changed to *RA confirm* (the build already warns strictly at 660 s). `m10a_hotcold_one_template_test` is marked RA (changed) and in stage D's list; two vectors added (`m10a_hotcold_vec_time_older2400_passes`, `m10a_hotcold_vec_time_older2016_tie_passes`); the `HotColdSeed` "after N days" is named in E33. Changed rows stay 16 (one in, one out). |
| **I-1** `thresh` costing untraced | Three M9 rows added, *RA confirm* (tests exist): `m9_cost_thresh_subsets` (A), `m9_cost_thresh_backstop` (A, its own row, not folded into the first), `m9_cost_thresh_unsignable_subset` (P). M9 94. |
| **I-2** stage D writes untested library code | **Fix (b), the coordinator's default:** no RA row needs either piece (`m10a_kit_hot_rerun_scope`'s "`upgrade` epoch 0 warns" is the existing test-without-`hot` warning; `m10a_kitnote_hot_upgrade_00_today` uses the builder's existing `upgrade` mode). The `upgrade`-mode rerun moves to M13b (`m13b_upgrade_heir_holds_hot_path_epoch0` writes it) and the admitted-roles report to M13a (`m13a_create_print_heir_holds_hot_path_hands`, `m13a_create_heir_holds_hot_path_not_needed`); stage D runs the rerun in `create` mode only. |
| m-1 | Stage C, D and TRACE reworded: the card-only change is depth and child → 0/0; the version bytes and the network argument already exist. |
| m-2 | **Fix taken: not counted** (not "fingerprint mandatory"): such a seat has no origin, so no signer counts it as its own; errata E34; asserted in `m3_render_policy_no_fingerprint_card`. |
| m-3 | **Fix taken: `Bip388Policy` records the dropped seats and `Seating` formats the letter** (not a `letters` argument); the M3 row asserts the record, `m10a_seat_policy_vec_dropped_seat_refused` the text. |
| m-4 | **Fix taken: a new `card::md1_version`** (not a distinct error variant); the RED calls it over all 16 values. |
| m-5 | Stage A: the property generators sort; the order-refusal vector comes from a raw swapping writer in the test support. |
| m-6 | Stage B lists `early_lines` and `window_end` beside `open_regions`. |
| m-7 | Every stage lists its Confirm rows by name (A 12, B 13, C 3, D 2). |
| m-8 | `m3_eval_vec_index_limit` marked *RA confirm*, with the S = 3 non-existence assertion. |
| m-9 | `m13a_create_print_order_of_move` (the review's `…move_steps`) carries a `5a12acd` note; M13's notes say so. Future notes: 10. |
| m-10 | Stage B: the interior-ρ and one-ρ vectors are decision-function vectors with pieces given directly; the block-cancel vector is card-level. |
| m-11 | **E32 reclassified as a build limitation**; stage E held only on the owner's open choice, with a deadline (before M13a), implementing the spec text if the owner has not chosen "refuse"; RA's close note records the held row. Not implemented in RA now: the owner may still choose "refuse". |
| m-12 | **Fix taken: hours under a day** (and "less than 1 hour"), not "after 0 days"; E33's default; pinned in `m10a_hot_open_slot_warn` and the hot/cold test. |
| n-1 | `m6_pay_distinct_origin_paths` Kind W. |
| n-2 | **Fix taken: the Q1 gate dropped** from `m4_hdr_u_field` (the header vectors keep Q1 through their own rows). Q1 33. |
| n-3 | The prose moved from Gate to Rule: 74 gated rows by script. |
| n-4 | `m10a_kitnote_hot_spends_today`'s note states the build's empty-list text correctly. |
| n-5 | The plan's status line, the `guard.rs` doc-comment item (stage B code) and the errata header (E30 on cite `5a12acd` lines) updated. |
| n-6 | Stage B: "none on the height axis unless a vector sits at a 2,016-block tie". |
| n-7 | TRACE's re-anchor log: the card-only change worded as depth and child. |
| n-8 | Every stage GREEN runs every merged phase's corpus drift gate. |

**R0 r2** (`agent-reports/R0-mr-RA-r2.md`): **GREEN**, 0 Critical, 0
Important, 3 Minor, 4 Nit, all folded:

| Finding | Fold |
|---|---|
| m-1 | M13b writes the `upgrade` rerun at epoch 0 and at the first receivable epoch, one row each (`m13b_upgrade_heir_holds_hot_path_first_epoch` added); stage D stays `create`-only. |
| m-2 | The phase table lists M13a and M13b as mr-cli plus mr-codec kits. |
| m-3 | Stage E has RED and GREEN steps, gates and a review; row `m3_lexer_repeated_placeholder_one_index` added. |
| n-1 | The two hot/cold vector rows are Kind V. |
| n-2 | FOLLOWUPS and the TRACE log say the 16 marked rows change and the new rows add the other rules. |
| n-3 | E33: M prints "less than 1 hour" under one hour, not "after M". |
| n-4 | The hot/cold vectors call `hot::hot_cold_guard` directly with a given `Ctx`, not a `create` run. |

TRACE mechanics after the r2 fold: 1,265 table rows, 1,264 active;
names unique; 1,252 quotes at their lines, 0 misses; M3 91, M10a 241
(P 70, V 27), M13b 87; kinds P 218, V 165, A 307; gates unchanged.


TRACE mechanics after the fold (by script): 1,263 table rows, 1,262
active, 1 retired; every name unique; 1,250 quoted rows each at its
line at `5a12acd`, 0 misses; per phase M3 90, M4 52, M5 31, M6 56, M7
12, M8 11, M9 94, M10a 241, M11 197, M12 109, M13a 177, M13b 86; gates
Q1 33, Q11 28, Q35 18 (74 rows); 195 F rows.

## 15. Re-anchor to spec `e69c7f1`

The spec moved from `5a12acd` through spec PR 5 (merged on master at
`eef1a62`: E29-E34, the E32 ruling "refuse", r43-r46) to spec PR 6's
head **`e69c7f1`** (the owner's Q11 ruling and r47-r49; merged on master
at `5adba54` and into the build branch at `370b2c6`, which the RB
worktree merged at `5f05659`). The step first anchored at `eef1a62`,
citing the Q11 ruling from the coordinator's relay because §9 Q11 still
read version 0 and *provisional*; it moved to `e69c7f1` when PR 6 was
ready, and every Q11 row now quotes the spec. If the spec moves again,
the diff from `e69c7f1` is re-checked the same way before RB (or any
later phase) is dispatched.

| Item | Result |
|---|---|
| TRACE | re-anchored to `e69c7f1` (its "Re-anchor log (`5a12acd` → `e69c7f1`)"): 1,313 active rows; 53 added (46 in M3-M10a: 37 new, 9 confirm; 7 in M11-M13b); 3 retired; 24 re-quoted (15 at `eef1a62`, 9 at `e69c7f1`); every quote re-checked at its line; the 28 layout Q11 gates gone, 2 new rows gated on Q11's open sub-item; 195 flag rows |
| Merged phases | 21 rows change behaviour, 57 are confirmed (after the R0 r1 fold): phase RB (§3), stages A-D, 115 names; 3 retired rows' tests deleted |
| Future phases | the per-phase notes in §3 (M11, M12, M13): 17 rows carry an `e69c7f1` note |
| Errata | E29-E34 folded by PR 5 (E31 amended, E32 as a decode rule); E25 ruled by PR 6; E35, E36 open; E37 new (open) |
| Spec PR 5 impact list (a)-(i) | every item found in the body and traced (TRACE log); the dominated-path example is only in the status block, and §6's rule is quoted instead |
| Spec PR 6 build impacts (1)-(9) | every item found in the body and traced (TRACE log); (4) is naming only; (6) and (9) are behaviour changes in merged M8 code (`chunked.rs`), (8) is built and gains vectors |
| RA whole-diff review (6 minor, 5 nit) | folded below |

**RA whole-diff fold map** (`agent-reports/whole-diff-mr-RA.md`):

| Finding | Fold |
|---|---|
| m-1 heir refusal order depends on role order | TRACE `m10a_kit_heir_tests_all_before_rerun` (stage D: `heir_tests` in two passes); errata **E37** for the spec thread |
| m-2 `other_card_letters` never read | `m10a_hotchild_sibling_letters_not_taken` changed (stage D): the search reads it and reports reuse in `HotChildChoice` for M13a's warning |
| m-3 E36 part 2 overstated | E36 restated: two routes (time delta: anchored, never past; height delta: past, but §6's deadline guardrail refuses without `--accept-deadline`) |
| m-4 `m4_hdr_vec_bundle_refusals_keep_reason` Rule contradicts E30 | Rule reworded (stage B confirm) |
| m-5 an "out of order" case is in order | the case swapped (stage B) |
| m-6 gate recorded differs from §6 | RA's Close and RB's Close say "`cargo nextest run --locked`, or `cargo test --locked --workspace` where nextest is absent"; §6 item 6 says the record names which ran; FOLLOWUPS `mr-build-box-nextest` |
| n-1 `KitCard::new` defaults to `Testnet` | stage D: the network is a parameter; M13 notes |
| n-2 E35's (0, 0) lead as two notes | kept; E35 stays open |
| n-3 seeded and plated seats not told apart | now needed: PR 5's text says "plate k" (E34 fold); stage A: `SeatSource` gains the distinction |
| n-4 capacity message "0 chunks as []" | stage B: an over-cap form with the 64 × 45 bound, used by M13a/M13b |
| n-5 `canonical()` cost | stage B: a comment |

**Coordinator addition.** CI's doc job, `RUSTDOCFLAGS="-D warnings" cargo
doc --locked --workspace --no-deps --document-private-items
--all-features`, is a gate of RB's stages and Close and of every phase
close (§6 item 7), after RA's gates missed two `invalid-html-tag` errors
(fixed in `c66c037` and `d3ed896`, now merged into the RB worktree).

**External facts checked for this re-anchor** (against source text, not
the draft; 2026-09-29):

| Fact | Source | Result |
|---|---|---|
| BIP 388: key information pubkeys pairwise distinct; the same placeholder twice needs disjoint `<M;N>` sets, so a repeated `@i` under `mr`'s single `/<0;1>/*` convention is not registrable (the lexer text's "no BIP 388 signer can register") | `scripts/factcheck/sources/bip-0388.mediawiki` L193, L195 | confirmed |
| md-codec 0.48.4 admits a repeated placeholder index (`validate_placeholder_usage` orders first occurrences only) and carries `Sha256`/`Hash256`/`Ripemd160`/`Hash160` tags, so `mr` must refuse or warn itself | `vendor/md-codec/src/{validate,tag}.rs` | confirmed |
| rust-miniscript `ff4732e` has the four hash terminals `Sha256`, `Hash256`, `Ripemd160`, `Hash160` | `vendor/miniscript/src/miniscript/decode.rs` L113-L119 | confirmed |
| The codex32 data alphabet `qpzry9x8gf2tvdw0s3jn54khce6mua7l`: index 31 is `l` (bits `11111`, every `mr1` chunk's first symbol) and index 30 is `7` (`11110`, version 15 with the flag clear); `u`, `a`, `7`, `l` are indices 28-31 (the `111`-topped symbols) | BIP 173 / BIP 93 alphabet; checked by script | confirmed |
| md-codec's `reassemble` floors each chunk's slice to whole bytes and discards 5 to 7 trailing bits and a non-zero pad bit unchecked (PR 6 r48 I-1, r49 m2) | `vendor/md-codec/src/chunk.rs` `reassemble_with_opts` L394-L402: `payload_byte_count = (symbol_aligned_bit_count - 37) / 8`, the remaining bits never read | confirmed (the build's own `parse_chunk` refuses both, so no RB code depends on md-codec here) |

### RB R0 r1 fold map

R0 r1 (`agent-reports/R0-mr-RB-r1.md`, 2026-09-29): **NOT GREEN**, 0
Critical, 2 Important, 7 Minor, 3 Nit. Every finding is folded with the
reviewer's fix.

| Finding | Fold |
|---|---|
| **I-1** stage B changes M8 tests called confirm or unmarked; the `m8_common` oracle unnamed | `m8_chunk_split_reassemble` (was confirm) and `m8_chunk_repair_index_gap` (was unmarked) are **RB (behaviour changes)**; `m8_chunk_header_layout`'s note names its `too_short`, `count_one` and `index_out_of_range` vectors; stage B names the `m8_common` rewrite from §3 *Chunked form* (version 15, 8-symbol minimum), the regenerated refusal vectors (`too_short` at 7 symbols, `count_one`, `index_out_of_range`, `too_many`, `index_gap`, `repair_index_gap`) and the non-TRACE tests (`m8_chunk_corpus_refusal_kinds`, `m8_props.rs`, `m8_chunk_form_diagnosed`); §3 RB's Order adds the reverse rule (a failing confirm row moves to Changed). Counts: 21 changed; confirm 55 before m-5. The unmarked row adds one name, so the total is 113 before m-5, not 112 |
| **I-2** stage C removed `TooManyPaths` and its bound | `TooManyPaths` and `MAX_PATHS` stay for `tree_paths` and `subset_paths` (§6 L6623, §7 L7486); the split-multi enumerator (`split_multi`, `signer_paths`, `member_subset_paths`, its binomial pre-check) goes in stage D after its six `kits.rs` callers move to v(S), with the two retired `m10a_signer_paths_*` tests; the `signer_paths` description corrected; TRACE's heir row and log say E29's split-`multi` refusal goes, not the bound |
| m-1 `verify` reuses `StubMismatch`'s text | stage D: a `verify` form naming the plate, both stubs and "re-mint that plate before engraving"; `accept` and `witness` do not apply to `Verify`; asserted in `m10a_stub_mismatch_verify_fails` |
| m-2 version-7 error under-pinned | stage B item (2): the header reader refuses at the version field given `PayloadForm::Single`, so `card::decode_string` refuses; `decode_strings` may add index and count; `m4_hdr_vec_version7_single_refused` asserts both routes |
| m-3 n-4 on the wrong error | re-scoped: the "0 chunks as []" text is `ChunkSizes` and unreachable; recorded, with a debug assertion; the capacity print stays on `ChunkCountOverMax` (item (3)) |
| m-4 stage C's `Tie::Strict` text | stage C changes `guard.rs`'s two strict template comparisons to `≤`; stage D deletes `Tie::Strict` in `hot.rs` |
| m-5 `00000000` rule untraced | `m10a_plate_record_fp_00000000_carried` (*RB confirm*); the scan of the spec's E29 defaults found one more merged-phase rule without a row, `m10a_kitnote_cheap_wallet_helper_no_clause` (*RB confirm*, checked first); the other E29 sites are traced at or near their lines or belong to M11-M13 rows. 115 names |
| m-6 E37's first pass order | per check: the every-seat rule over every role, then the test without `hot` over every role, then every rerun (stage D, E37, TRACE row with role-swapped pairs) |
| m-7 reserved version vs width | the reserved set is derived from `PROVISIONAL_VERSION_BITS`, with a test that width 3 gives exactly {7} (stage B item (2), TRACE `m4_hdr_version_all_ones_reserved`) |
| n-1 chunk sets outside M8 | stage B's Vectors name the five framed M6 vectors and `m7_id_vec_chunked_form` |
| n-2 descriptor layer of v(S) | stage C's Code lists it |
| n-3 items numbered one to one | stage B's Code lists (1)-(9) |

TRACE mechanics after the fold (by script): 1,318 table rows, 1,313
active; names unique; 1,306 quoted rows at their lines at `e69c7f1`, 0
misses; 21 RB-changed, 57 RB-confirm (48 main, 9 added), 17 future
notes; gates Q1 36, Q11 2, Q35 18.

## 16. Re-anchor to spec `90ce628`

The spec moved from `e69c7f1` (spec PR 6, merged at `5adba54`) to spec
PR 7's head **`90ce628`** (branch `claude/project-thread-4lxmv5`):
`772c035` the owner's ruling on the Q11 `--no-fingerprints` lever
("Also suggest it"), `a6b7d3d` the build errata E35-E37 fold, `ef84ad7`
the r50 fold and `90ce628` the r51 fold. PR 7 is reviewed through r51
and **not merged**: the RC worktree (branch `rc-reanchor`, base
`bbcd8fa`, the build branch with RB merged) takes the spec file from
the fetched branch, byte-identical to `git show 90ce628`. If PR 7
merges with any change, the diff from `90ce628` is re-checked the same
way before RC (or any later phase) is dispatched.

| Item | Result |
|---|---|
| TRACE | re-anchored to `90ce628` (its "Re-anchor log (`e69c7f1` → `90ce628`)"): 1,323 active rows; 6 added (3 in M3-M10a: 2 new, 1 confirm; 3 in M11-M13b); none retired; 1,307 rows moved, 4 re-quoted; 1,316 quotes re-checked at their lines, 0 misses; gates Q1 36, Q35 18, no Q11 |
| Merged phases | 7 rows change (4 behaviour, 3 with added cases), 12 are confirmed (after the R0 r1 fold): phase RC (§3), stages A-B, 21 names |
| Future phases | the per-phase notes in §3 (M10b none, M11, M13a, M13b): 12 rows carry a `90ce628` note (9 existing, 3 added) |
| Errata | E35-E37 folded by PR 7 (E35, E36 as the build defaults, E36 (1) the build's vector, E36 (2) with the named inputs; E37 per check, with r50 N-4's "every heir role that lists `hot`"); E38-E42 not in PR 7, open, listed for the spec thread (FOLLOWUPS `mr-spec-errata-e38-e42`) |
| Spec PR 7 build impacts (1)-(11) | every item found in the body and traced (TRACE log): (1), (2), (4), (7) confirm; (3) and (6) change merged code (stage A); (5) merged into (3); (8), (11) confirmed for the library's kit notes (stage B), the rest M13a; (9) M13a; (10) M13b |
| Q11 lever | the owner's ruling is spec text (`772c035`); no row carried its gate since RB |
| RB whole-diff r2 (1 minor, 2 nit) | folded below |
| New spec defects | none found at `90ce628`; the RC build found E43 (below) |

**RB whole-diff r2 fold map** (`agent-reports/whole-diff-mr-RB-r2.md`,
GREEN):

| Finding | Fold |
|---|---|
| m-1 two day counts print bare (the lock-up gap line in `guard.rs`, `fmt_duration`) | stage A: both through `tip::fmt_int`; `m9_guard_readings_thousands_separators` changed, with a guard-lines fixture of at least 1,000 days |
| n-1 `grp` between `chunk_sizes_text` and its doc comment (`error.rs`) | stage A: code only, the doc block moved; no row |
| n-2 `card.rs` `PayloadDecode` bare counts | stage A: both numbers through `tip::fmt_int`; the same changed row, with a case over 999 bits |

**Facts checked for this re-anchor** (2026-09-29):

| Fact | Source | Result |
|---|---|---|
| The build refuses a deadline lock at or before the tip as "already past" and applies the lead test only after | `crates/mr-codec/src/guard.rs` `deadline_verdict` (`if v <= now`, then `v - now < need`) | confirmed: at lead 0 a lock at the tip is refused; RC stage A changes it |
| The first receivable epoch at lead 0 can put an anchored lock exactly at the tip (`A + e·Δ ≥ tip + lead`, equality admitted) | `crates/mr-codec/src/eval.rs` `try_first_receivable_epoch` | confirmed: so today `create`'s first receivable epoch and the deadline guardrail disagree at lead 0, which r50 I-1 fixes in the spec |
| The build's block-cancel vector uses a 31,536,000 s time delta, not the spec's 87,000,000 s with lead 0 | `crates/mr-codec/tests/corpus_m9.rs` | confirmed: rebuilt in stage A |
| The build has no `or_i` refused-removal vector; its `m3_walk_vec_remove_in_or_d_x` is `wsh(or_d(or_i(and_v(v:pk(@0),pk(@1)),pk(@2)),and_v(v:pk(@3),older(144))))` | `crates/mr-codec/tests/corpus_m3.rs` | confirmed: added in stage A |
| rust-miniscript: `or_d(X,Z)` refuses an X that is not dissatisfiable, with "requires its left child be dissatisfiable"; `and_v` is never dissatisfiable | `vendor/miniscript/src/miniscript/types/correctness.rs` `or_d` (`LeftNotDissatisfiable`) and `and_v` (`dissatisfiable: false`); the text in `types/mod.rs` L81 (rust-miniscript `ff4732e`) | confirmed: `and_v(v:pk(@1),pk(@2))` as `or_d`'s X is ill-typed, as r50 I-2 says; the stage A test checks it against the vendored crate too |
| The library's kit-note order | `crates/mr-codec/src/kits.rs` `kit_notes` | consents → privacy → origin paths → read-by-`mr` → parent-plate → block table, every unordered line before the run: matches items (8) and (11) for the lines it emits |
| E38-E42 are not addressed by PR 7 | `git diff e69c7f1 90ce628 -- design/SPEC_refugium_mr1.md`: no hunk touches §3 *Chunked form*'s count rule, §4's shared-path plate rule, §5c's hot/cold single-key rule or §6's dominated-path vector; the §5c spend-today hunks change the vector inputs only, not what the refusal names | confirmed: all five stay open |

### Re-anchor during the build: `90ce628` → `9c0dc44` (RC stage C)

Spec PR 7 moved to `9c0dc44` (reviewed at r52, not merged): `1b86496`
folds the build errata E38-E42, and `9c0dc44` folds r52's 6 minor and 5
nit findings, with no owner ruling changed. RC's anchor is now
`9c0dc44`.
- The spec file is taken byte-identical (`802cc92`).
- The TRACE quotes are re-located by script: 1,314 rows moved, each to
  its diff-mapped line. One row was requoted
  (`m10a_hotcold_one_template_test`, r52 M-5), and there are 0 misses.
- Build impact items (1)-(5) are traced (TRACE "Re-anchor log
  (`90ce628` → `9c0dc44`)"). Items (1), (3) and (5) add rows in stage C.
  Item (2) adds a confirm row, and M13a gets the typed-`@j` note. Item
  (4) needs nothing.
- E38-E42 are folded. E43 is new, from the RC build.
- If PR 7 merges with further changes, the diff from `9c0dc44` is
  re-checked the same way.

### RC R0 r1 fold map

R0 r1 (`agent-reports/R0-mr-RC-r1.md`, 2026-09-29): **NOT GREEN**, 0
Critical, 2 Important, 2 Minor, 3 Nit. Every finding is folded with the
reviewer's fix.

| Finding | Fold |
|---|---|
| **I-1** `m9_guard_deadline` asserts the old tie but is unmarked | marked **RC (behaviour changes)**, stage A: "closer than --min-lead to the tip" at a lock equal to the tip under a positive lead, plus an "already past" case one block before |
| **I-2** stage B's confirm rows do not test the E35 and r50 texts | the reviewer's five cases added to `m10a_kitnote_hot_empty_list_form` (1)-(3), `m10a_kitnote_hot_upgrade_00_today` (4) and `m10a_kitnote_cheap_wallet_not_restorable` (5), written first in stage B's RED commit; the three rows move from confirm to **changed**, since their tests change; `m10a_kitnote_hot_empty_list_form`'s TRACE note now describes the test that will exist |
| m-1 malformed TRACE row `m3_walk_vec_remove_andor_z_in_or_d_x` | pipe escaped (`policy\|md1`); Rule restated: admitted as `wsh(or_d(andor(pk(@0),pk(@1),0),pk(@3)))`, sane |
| m-2 E36 library lead units | the five confirm notes state `lead_blocks: 4_320`, `lead_seconds: 0` (and the hot/cold `delta_height`) and why the height lead is inert; stage B's "Lead units" item; the M13 note says the CLI vectors use `Lead::from_days(0)` |
| n-1, n-2, n-3 stale doc and test comments | stage A's Code, comments only |

TRACE mechanics after the fold (by script): 1,328 table rows, 1,323
active; names unique; 1,316 quoted rows at their lines at `90ce628`, 0
misses; 7 RC-changed, 12 RC-confirm (11 main, 1 added), 12 future
notes; gates Q1 36, Q35 18. 21 names at RC's close (2 new, 7 changed,
12 confirm).
