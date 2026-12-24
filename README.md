> **⚠ ALPHA SOFTWARE — NOT READY FOR REAL FUNDS.** mnemonic-refugium is under active development. It has not been audited and still
> needs much work and testing. Formats, commands and output may change without notice. Use it only with test seeds and
> testnet/signet coins. This repository is a periodic snapshot of the development tree.

**This copy is old and no longer updated. The current code is at <https://github.com/bg002h/mnemonic-refugium>.**

# mnemonic-refugium

Refugium: epoch-based deep cold storage wallet sets, and the `mr1` backup card
that lets one set of SeedHammer plates back up every wallet in a set.

Status: pre-release 0.1.0-alpha.2; not v0.1.0. The design is
`design/SPEC_refugium_mr1.md`; the build plan
`design/IMPLEMENTATION_PLAN_mr_v0_1.md` is frozen at M15 (its header says
what records the build since); `design/IDEA_refugium.md` is the
original idea (F-682, copied from mnemonic-engrave).

The Rust workspace has three crates:

- `crates/mr-codec`: the reference library (no CLI dependencies).
- `crates/mr-cli`: the `mr` binary, the verbs of spec §7.
- `crates/mr-sitting`: the `mr-sitting` binary (Linux only), the program
  that makes the seeds of a plan on the offline computer, checks plates
  and writes the SeedHammer's kit payload (`design/SPEC_mr_sitting.md`).
  Its manual chapter is the toolkit's
  [`mr-sitting`](https://github.com/bg002h/mnemonic-toolkit/blob/master/docs/manual/src/40-cli-reference/46-mr-sitting.md).

`mr` keeps its Refugium verbs. Only `repair` moves: the toolkit's `mnemonic repair` is planned to accept `mr1`, and `mr repair` is planned for removal. Until then, repair an `mr1` string with `mr repair <mr1 strings>`. Full table, for the other formats too: [Which tool owns which verb](https://github.com/bg002h/mnemonic-toolkit/blob/master/docs/manual/src/50-comparing/51-format-decision.md#which-tool-owns-which-verb).

For developers and new agents, start with [AGENTS.md](AGENTS.md) and the
[Refugium architecture guide](docs/architecture/README.md). It gives an overview of
the CLI, the shared codec and the separate refugium-wallet GUI workspace: ownership,
dependencies, invariants and where to change what.

md-codec comes from git at a pinned rev, and `vendor/` holds every dependency
for offline builds; `ci/repro/vendor-freshness.sh` checks it.

## Install / update

Install `mr`, or update it after a new snapshot (`--force` replaces the installed copy):

```
cargo install --git https://github.com/bg002h/mnemonic-refugium-alpha --locked --force mr-cli
```

The desktop app `mr-gui` lives in a separate repository that is not public yet.

`mr-sitting`, the sitting program, installs the same way: `cargo install --git
https://github.com/bg002h/mnemonic-refugium-alpha --locked --force
mr-sitting`. Its steel plates step and its
`kit-write`, `kit-wipe` and `erase-sealed` commands run picotool 2.0 or later,
found on `PATH`, and your user must be able to open the RP2350 in BOOTSEL mode
(a udev rule). The stick image will ship both; until then, install picotool
yourself and check it with `picotool version`.

`mr-sitting practice` serves the SeedHammer emulator from
`/usr/share/mr-sitting/emulator/`: the files `index.html`, `wasm_exec.js` and
`emu.wasm` that the seedhammer fork's `cmd/emu/build.sh` builds, readable by
your user. The stick image will install them; until then, copy them there
yourself, for example `sudo install -D -m 0644 -t
/usr/share/mr-sitting/emulator/ index.html wasm_exec.js emu.wasm`. Without
them, practice warns and lets you cut no steel plate.

`mr --version` names the commit it was built from, for example
`mr 0.1.0-alpha.2 (ee692025)`: compare it with the head of this repository's `main` branch to see whether the
installed copy is current. `-dirty` after the hash means a tracked file
differed from that commit (for `mr`, as of the last change to the workspace
manifest, `Cargo.lock` or the three crates' sources or manifests; a `cargo
install --git` build is always clean);
`(unknown)` means the build could not read a git checkout of the repository
(none there, no `git`, or git refused it). `mr-sitting --version` prints the
same stamp as `mr`. `mr-gui --version` prints the same
stamp, but its `-dirty` is as of the last commit or checkout only, and its
reproducible Nix builds have no git checkout, so they print `(unknown)`.
