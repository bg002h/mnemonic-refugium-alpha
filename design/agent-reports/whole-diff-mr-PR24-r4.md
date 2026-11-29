Verdict: RED, 0C / 0I / 1M / 1N

The fold fixes N-r3-2 and N-r3-3. N-r3-1 is only half done: the one usage error it targets is fixed, but `member` has other exit-2 paths that still print the Coldcard line. That makes the new manual and TRACE wording false.

## Critical
None.

## Important
None.

## Minor

**M-r4-1. Other `member` exit-2 usage errors still print the Coldcard line, so "a usage error (exit 2) prints none" is false.**
- `crates/mr-cli/src/member.rs:80` pushes the line first. Only the keys check removes it, at `member.rs:94-95`, just before the `Failure::usage` at `member.rs:97`.
- Further usage errors are reachable after the push. They go through `a.keys.read(r)?` and `seat::language_fold` / `a.seeds.read` (`member.rs:203-204`):
  - `keys.rs:60`: `--keys` value `@1abc`, "a binding is `@i=<key>`".
  - `keys.rs:65`: `--keys` value `@x=…`, "`@i` takes a seat number".
  - `keys.rs:84`: `@N=` given twice.
  - `seat.rs:117` and `seat.rs:122`: `--seed-language` or `--accept-seed-language` given with keys but no `--seeds`. I confirmed this by reading the code, not by running it.
- Probe: a throwaway test, reverted. It ran `member` on the owner-heir fixture with `--keys "@x=abc"` and with `--keys "@1abc"`.
  - Both exit 2, with stderr ending `mr: \`--keys\` value 1: …`.
  - Both print the Coldcard line once (count 1).
  - A probe with `--seed-language 1=english` and no keys hit the keys check first, so it printed none.
- Wrong claims:
  - The comment at `member.rs:77-81`: "`member`'s one usage error (no keys) takes it back off, so no usage error prints it".
  - The manual (toolkit `693c118`, `45-mr.md` around L355-357): "A usage error (exit 2: a flag clap refuses, or a card with an unkeyed seat given neither `--keys` nor `--seeds`) prints none".
  - TRACE: the Build review r3 paragraph ("no usage error prints it") and the `m11_member_print_coldcard_line` row ("`member`'s own usage error … prints none").
- Fix options:
  - (a) In `main.rs`, drop the trailer when `f.code == USAGE`. This is the general fix and handles all paths at once.
  - (b) Restrict the wording to "an unkeyed seat given no keys prints none" and say bad bindings or seed-language misuse still print it.
  - (c) Push the trailer lazily, but the implementer already rejected that for the unreadable-card and `--for-spend --as md1` refusals.
- No secrets in the output. The probe printed only public fixture seeds, and I reverted it.

## Nit

**N-r4-1. The N-r3-2 ordering assertion is not touched by `7aa396b`.** The ordering check in `m11_member.rs` (around L1627-1631, the `cc < last` assert) passes with or without the GREEN commit. It was already satisfied at the RED commit, and `main.rs` guarantees the order. It is a valid regression pin but not a mutation witness. Noted only.

## What I checked

- **Report and diff.** I read the r3 report and the full `79da33f..36aa853` diff (`member.rs`, `m11_member.rs`, `m9_guard.rs`, TRACE) and toolkit `693c118`.
- **Claim 1: trailer left first, not moved below the keys check.**
  - True. The push is at `member.rs:80`, before `--for-spend --as md1` (`member.rs:81`) and `read_card` (`member.rs:86`). It is removed only at the keys check.
  - Every non-usage refusal still prints the line exactly once. `main.rs` calls `report.write()` before `mr: …`. The `m11_member_print_coldcard_line` open-row run asserts count 1.
  - The "unreadable card and `--for-spend --as md1`" justification is accurate.
- **Claim 2 (N-r3-2): test assertion.** True. The assertion `cc < last` compares the Coldcard line's position with the last stderr line starting `mr: `.
- **Claim 3 (N-r3-3).** True. "latest" became "earliest" in the doc comment at `m9_guard.rs:525`. It is correct, since the lock opens earliest at 540 s per block.
- **Exit-2 audit.**
  - `Failure::usage` is built at `address.rs:68`, `create.rs:1394`, `verify.rs:219`, `keys.rs:60/65/84`, `seat.rs:117/122` and `member.rs:97`.
  - `keys.rs` and `seat.rs` are reachable from `member`. That is M-r4-1.
  - `From<mr_codec::Error>` always gives exit 1.
  - clap errors return before the worker thread runs, so they print no Coldcard line.
- **Mutation.**
  - The pre-mutation baseline passed (`/home/claude/refugium-build/r4-green.txt`).
  - I ran `git revert --no-commit 7aa396b` and then ran `m11_member_print_coldcard_line`.
  - It FAILED at `m11_member.rs:1636`: the usage-error run showed "unexpected 'a Coldcard signs'", with `mr: member needs the keys` on stderr (`r4-mut.txt`).
  - I restored with `git reset --hard 60ac5e0`.
  - The new usage-error assertion is a genuine witness for `7aa396b`.
- **Merge `7376718`.**
  - The remote's `member.rs` changes are an import, a `let mut seeds`, a `seat::language_fold(...)` call, and a `consent_flags(a, &read_as)` signature change.
  - None touches the trailer or the keys check, so there is no semantic interaction.
  - The `language_fold` call sits after the keys-check usage return.
  - The remote's `seat.rs` usage errors at L117/L122 were already in the base; they are part of M-r4-1.
- **TRACE.**
  - I re-parsed the 8-column rows with `\|` escaped and RETIRED excluded.
  - M9 is 111, M11 242, M13b 181, JF3 35, with no duplicate names.
  - The "Counts per phase" Total row says 1,668, which matches the prior recount.
  - The merge paragraph (JF3 at 35, table unchanged) is accurate.
  - The Build review r3 paragraph says "no row added; one changed in place". That is true, but its "no usage error prints it" text carries M-r4-1.
- **Run setup.**
  - `CARGO_TARGET_DIR=/home/claude/refugium-build/target`, `CARGO_INCREMENTAL=0`, no `--release`, nothing under /tmp.
  - Targeted `cargo test --locked -p mr-cli --test m11_member`. The full suite was not rerun.
- **Final state.**
  - The worktree `/home/claude/wt/pr24` is clean at `60ac5e083`. Nothing was committed.
  - Logs are `r4-green.txt`, `r4-mut.txt` and `r4-probe.txt` under `/home/claude/refugium-build/`.
