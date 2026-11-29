# Refugium architecture

Refugium describes families of Bitcoin wallets parametrically: an `mr1` card stores
templates, seats, epoch rules and recovery metadata from which member wallets are
reconstructed. This overview says who owns what, how the pieces depend on one another,
which invariants hold, and where a change usually starts. It names no versions,
revisions, dates or counts, because those change with every commit; read manifests,
lockfiles, CI definitions and the specifications for them. It complements the normative
specification and the user manual, and where it disagrees with the code or the
specifications they win.

**Scope.** The `mr` CLI, the `mr-codec` library and the `mr-gui` desktop wallet. The
`ms1`, `mk1` and `md1` formats it builds on are described in the
[constellation guide](https://github.com/bg002h/mnemonic-toolkit/tree/master/docs/architecture).
The separate `mnemonic-gui` utility is a different application. Device and firmware
integration is not described here.

## Repositories and crates

| Repository | Crate (binary) | Owns |
| --- | --- | --- |
| mnemonic-refugium | [`mr-codec`](../../crates/mr-codec) | The card format and wallet mathematics: framing, headers, cards, epochs, seats, identity, descriptor and address rendering, guards, repair; and the application layer (`app`) behind the `api` surface. No CLI dependencies |
| mnemonic-refugium | [`mr-cli`](../../crates/mr-cli) (`mr`) | Argument parsing and ordering, terminal interaction, final stream writes, CLI-only verbs |
| [refugium-wallet](https://github.com/bg002h/refugium-wallet/tree/main/crates) | `refugium-node` | The Bitcoin Core client: RPC, credentials, connection checks, jobs |
| refugium-wallet | `refugium-view` | GUI-free view models, state machines, request construction, gates and effectful runners for each screen |
| refugium-wallet | `mr-gui` | The launcher, Slint wiring, worker threads, presentation and platform integration |

`mr-gui` is a binary in refugium-wallet, not a third repository.

## Dependencies

```mermaid
flowchart TD
  CLI["mr-cli (mr)"] --> CODEC["mr-codec"]
  GUI["mr-gui"] --> VIEW["refugium-view"]
  GUI --> NODE["refugium-node"]
  GUI --> CODEC
  VIEW --> NODE
  VIEW --> CODEC
  CODEC --> FMT["md-codec / mk-codec / ms-codec / miniscript"]
  NODE -->|"loopback JSON-RPC, cookie auth"| CORE["Bitcoin Core"]
```

The wallet takes `mr-codec` by git revision, not from a path, so the GUI can lag
`mnemonic-refugium`; a new codec API is unavailable to it until that pin is moved on
purpose. Both workspaces repeat the same rust-miniscript git patch, because a
dependency's patch table does not configure its consumer. `mnemonic-refugium` keeps its
`md-codec` revision equal to [`mnemonic-engrave`](https://github.com/bg002h/mnemonic-engrave/tree/master/crates/me-cli)'s
so one descriptor codec serves an app that links both, but neither repository depends
on `mnemonic-engrave`.

## Main flows

**Card to member wallet.** Framing admits strings and chunks, `header` and `card`
recover exact-bit payloads, shapes, seats and paths, a template is interpreted at an
epoch, and `lower` and `render` produce member descriptors and addresses. Guards add
operational admission checks. Chains and addenda evaluate through the chain module,
so deriving from an isolated card can miss chain context.

**Identity.** The set id excludes horizon, bundle, seat-letter and own-wallet
metadata; the card digest covers every field. Equal set ids do not prove identical
plates. Filling a seat with a public key is likewise not the same as tying that key to
the intended wallet: seating, seat checks, policy stubs, fingerprints and optional
seed evidence each play a part.

**Repair and verify.** Repair finds checksum-clean strings and then explains the card;
its success is not wallet authentication. Verify compares the requested digest or set
id, ground truth and the supplied seat, key and seed evidence, and may report
qualified results. Keep report text and conditions, not only exit codes. Rules that
limit minting a new card must not reject recovering or exporting an existing one.

**Application API.** The `api` module is the supported surface; `app` holds the policy
it runs and is hidden from documentation. Each call takes a request, an explicit
network and an `Io` implementation, and returns an `Outcome` with a report and either
an exit code and value or a failure. The CLI and GUI are adapters over it, with parity
tests for selected cases. Callers run it on a thread with `par::STACK_BYTES` of stack;
the API does not create that thread. Secret-bearing requests use zeroizing storage,
which is not a complete erasure guarantee. Read `api.rs` on the checkout you will
change for the current calls.

**GUI.** `mr-gui` starts a launcher that supervises a UI child process and falls back
between renderers. Slint callbacks enter Rust controllers; blocking work runs on
worker threads through `worker::mr_call`, which supplies the required stack. View
models decide gates and invalidation; they are GUI-free, not effect-free. The
connected round runs Create (mint through the API), Restore (verify first, then a
Core watch wallet), Balance, Receive and Send. Some screens, such as the dashboard
and older wizard, still use fixtures; check source and the wallet's UI specification,
not a screen's appearance, for what is real.

**Core and state.** `refugium-node` calls Core only inside a job the holder started,
with a one-job lock and centralised reply classification; there is no background
polling. Its method set has no signing, finalization or broadcast, so Send only
builds and saves an unsigned PSBT. Core owns the watch-wallet files. The application
keeps remembered cookie paths and scan records under the platform config directory
and writes user-selected files such as kit notes and PSBTs. There is no encrypted
profile store.

## Invariants

- `mr-codec` has no CLI dependency; application policy lives in it so the CLI and GUI
  cannot drift.
- Printed commands must run as printed; the TRACE rows for them are checked to
  execute what they print.
- Set id differs from digest, seat filled from seat tied, repair from verification.
- A spec change reaches the build through its build-impact notes, the errata and
  TRACE rows; the original implementation plan is frozen.
- Tests and documentation use synthetic inputs, never an operator's wallet material.

## Where to change X

| Change | Primary owner | Follow-through |
| --- | --- | --- |
| Card bits, epochs, seats, identity | `mr-codec` domain modules | Normative spec, TRACE, independent vectors, recovery cases |
| Roles, refuges, timelocks, public-plan analysis | `mr-codec` `kits/` and `plan_analysis/`, spending | Spec, typed API results, GUI consumer pin |
| Shared create, verify, export, address behavior | `mr-codec` `api` and `app` | CLI adapters and parity tests, GUI consumer pin |
| CLI flags and verb wiring | `mr-cli` (`main.rs` and each verb's arguments) | Flag-coverage tests, [toolkit `mr` manual chapter](https://github.com/bg002h/mnemonic-toolkit/tree/master/docs/manual/src/40-cli-reference) and the manual revision pin |
| Printed advice, refusals, kit and handout text | `mr-codec`: `app/` reports, `kits/`, `error`, `handout`, `plates`, the `*_text` modules and the `*.in` pages; `mr-cli` only for flag help and CLI-only verbs | TRACE row and printed-command run, insta snapshots, toolkit `mr` manual chapter and revision pin |
| GUI gates, state and invalidation | `refugium-view` | Scripted-Core and model tests, Slint callbacks |
| RPC, credentials, jobs | `refugium-node` | Failure transitions, transport and regtest tests |
| Layout, interaction, launcher | `mr-gui` | Accessibility, headless UI, platform and screenshot checks |
| Device or offline Sitting behavior | Future integration owners | Current plans and the verified firmware handoff |

## Specifications and further reading

- Normative: [SPEC_refugium_mr1.md](../../design/SPEC_refugium_mr1.md), with
  [TRACE](../../design/TRACE_mr_v0_1.md) rows (one rule, one test) and
  [errata](../../design/SPEC_ERRATA_mr_v0_1.md).
- API contract: [SPEC_mr_codec_api.md](../../design/SPEC_mr_codec_api.md).
- Design and plans: [W-14 roles and seeds](../../design/DESIGN_w14_refugium_roles_seeds.md);
  the [original plan](../../design/IMPLEMENTATION_PLAN_mr_v0_1.md) is frozen.
- Debt and deferred work: [FOLLOWUPS](../../design/FOLLOWUPS.md), and the wallet's
  [specification](https://github.com/bg002h/refugium-wallet/blob/main/design/SPEC_ui_refugium_wallet.md),
  [framework decisions](https://github.com/bg002h/refugium-wallet/blob/main/design/SPEC_framework_slint.md)
  and [plan](https://github.com/bg002h/refugium-wallet/blob/main/design/IMPLEMENTATION_PLAN_mr_gui_v1.md).
- Process, gates and instruction loading: each repository's `AGENTS.md` and `CLAUDE.md`.

## Keeping this guide useful

Update it when an owner, a dependency edge or an invariant changes, not for commits.
Put undecided questions in [OPEN_QUESTIONS.md](OPEN_QUESTIONS.md). Check links with
`python3 docs/architecture/check.py`; it validates paths, not claims, so review the
diagram and owner table against the manifests when editing them.
