# Whole-diff review r4: M12 (`mr export`) r3 fold

- **Repo:** `/home/claude/refugium-build`, branch `claude/project-thread-o0042a`, HEAD `e8aa1fb`.
- **Reviewed:** `git diff 0e7232c..e8aa1fb`, the r3 fold. It has 4 commits: RED `4e1ccc9`, GREEN `609970a` and `c28e9a8`, and docs `e8aa1fb`.
- **Prior review:** `whole-diff-mr-M12-r3.md` (RED: r3-I-1, m-r3-1, m-r3-2, n-r3-1, n-r3-2).
- **Reviewer:** independent adversarial confirmation reviewer (r4), 2026-09-29.
- **Method:**
  - No source file was modified.
  - The probes were one throw-away integration test, `crates/mr-cli/tests/zz_r4_probe.rs`, built on the `m11_common`/`m12_common` fixtures. It held CLI probes and library-level probes, and was deleted before this commit, so the tree is clean.
  - Probe outputs are in `/home/claude/scratch-r4/` (`probe-cli.txt`, `probe-residual.txt`).
  - No `--release`, and nothing under `/tmp`.

## Verdict

**GREEN: 0 Critical, 0 Important, 2 Minor, 2 Nit.**

- **r3-I-1 is closed.** The reviewer's repro and every variant I tried emit the real wallet when its seeds and plates are given. In every run the emitted figure equals the count line, no seating mixes seeds over the seats of one fingerprint, and the "no given seed has its fingerprint" warning appears only when it is true.
- **m-r3-1 is closed as a mechanism.** A stray's fill no longer claims an undecided seat, so no plate pick overwrites half of it.
- **The residual it leaves is Minor, not Important** (m-r4-1 explains why). But the residual is **not recorded** anywhere in the repo, and the brief's description of it is inaccurate.

## Critical

None.

## Important

None.

## Minor

### m-r4-1: m-r3-1's residual is not recorded, and it is not the case the brief describes

**The brief's case works.** The brief says E46 records this residual: "only one of the group's plates given: the real wallet, stray at both seats, is not emitted". I checked E46 (`SPEC_ERRATA_mr_v0_1.md:2459-2471`), the TRACE r3 log, FOLLOWUPS and the four commit messages, and none of them states it. E46 says only "the stray's fill is whole over the other seats".

The described case is also not a failure. I probed it at library level on the m-r3-1 card: MULTI, letters A, B, A, seat 0 on its own path, and seats 1 and 2 sharing a path. The inputs were a wrong plate at seat 0, B's plate b1 only at the shared path, and seed A. In that case:
- no undecided group forms;
- the stray's group is `seats @0, @2`;
- the real wallet (A@0, b1@1, A@2) is emitted.

This holds with and without a Fingerprints TLV.

**The real residual.** It needs an undecided group that lacks the real key of a same-letter seat, for example b1 plus a foreign plate c2 at the shared path. With a wrong plate at seat 0, seed A and `--try-seatings`, the results are:
- factors `plates at …: 2`, `seats @0: …: 2`;
- 4 seatings, all full;
- real wallet **not** emitted. This holds with and without a TLV.

**It does not come from the fold.** The same miss happens with no stray at all:

| Inputs | Result |
|---|---|
| Correct plate at seat 0, b1, c2, seed A | 2 seatings, real wallet absent |
| b1, c2, seed A | 2 seatings, real wallet absent |

The cause is the base rule that a seat an undecided plate group holds is filled by no seed. That rule is `open()` (`seating.rs:1741-1750`) together with (d)'s M10a comment at `:1620-1623`, which is spec §5c's "a seat left to candidates is filled by none of them". The fold makes the stray follow that rule, where before it wrote half a fill that was then overwritten. So nothing regresses: before the fold, this case was not emitted either.

**Severity.** This is why it is Minor and not Important:
- the behaviour is the spec's own rule for undecided seats, not an M12 defect;
- it needs a foreign plate at a shared path;
- M12's fold only aligned the stray with that rule.

It is still a silent miss. The count line reports every seating as emitting, and none of them is the wallet.

**Fix.**
- Record the residual accurately in E46: "a seat an undecided plate group holds is filled by no seed, stray or not. When the group lacks the real key of that seat (a foreign plate at the shared path), the wallet is not among the seatings".
- Add a FOLLOWUPS item for the spec thread. It should ask whether `--try-seatings` should offer each seed of the seat's letter as one more option inside the plate group. That would add one more pick per seed at each group seat of the seed's letter, and the stray's whole fill would join the group's pick instead of skipping it.

### m-r4-2: a given seed that ends up seated nowhere gets no note

After the r3-I-1 fix, the stranger seed in the reviewer's repro is no longer tried anywhere. That is correct, because the owner holds seat 3's fingerprint. But nothing on stdout or stderr says that seed 2 was not used. The output is `rule: … @3=undecided` and then two seatings, neither of which names seed 2 (`probe-cli.txt`, "P1 repro").

An heir who passed a second passphrase variant cannot tell whether it was tried. A line such as "seed 2 (dd190b9a) has no seat's fingerprint and every seat of letter A is held: not tried" would fix that.

This is a presentation gap, not a correctness one.

## Nit

- **n-r4-1:** In the repro, the `rule:` and `seat @3:` lines print `@3=undecided` / `seat @3: undecided`, while seating 1 prints `@3=missing`. After the fold, seat 3 belongs to a stray group whose rule fill is "missing". So "undecided" is the candidate-group wording applied to a seat whose rule answer is missing. It is harmless, and it is a wording choice for the spec thread.
- **n-r4-2 (n-r3-2 audit):** The literal audit (`m12_fold_e45.rs:166-185`) now names its patterns explicitly (`code:2`, `ExitCode::from(2`, `exit(2`, `Ok(2`). That is accurate and fine as a guard. It still misses two things:
  - a new named constant equal to 2, such as `const X: u8 = 2`;
  - a bare tail `2` in a `Result<u8, _>` function.

  The preceding comment at `:153`, "Exit 2 is reached only through `Failure::usage` and the parser", is literally false for `repair`: `exit_codes::REPAIR_FAILED = 2` is spec §3's code. The comment should name that exception.

## Confirmed (probe evidence)

**1. r3-I-1: the fix and its variants.**

The fix is in `crates/mr-codec/src/seating.rs:1879-1884`. `fp_candidates` skips a seat whose fingerprint a live seed of its letter has. Under a TLV, `bc()` fills an open seat with any matching non-stray seed (`:1777-1787`), so an open, matched seat is always a stray's. `stray_fills` then takes it, because it is unfilled and not a candidate seat.

| Probe | Result |
|---|---|
| Reviewer's repro (A, B, C, A + TLV, wrong plate @0, plates 1 and 2, `--seeds owner,stranger`) | `seatings: 2: 2 descriptors (1 … leaves a seat missing)`; seating 2 is `@0=seed 1 (5bd0c5f2) … @3=seed 1 (5bd0c5f2)`; owner-alone descriptors ⊆ output; no false warning; exit 0 |
| Stranger listed first | same, with the owner as seed 2; subset true |
| Two strangers | same 2 seatings, subset true |
| + correct plate 4 at seat 3 | 2 seatings, 4 descriptors, subset true |
| Wrong plate at seat 3 instead of 0 | 2 seatings, `@0=seed 1 … @3=seed 1`, subset true |
| Two A seeds with different fingerprints (seat 0 = A1, seat 3 = A2), wrong plates at both, `--seeds A1,A2[,stranger]` | 4 seatings = 2 × 2, 8 descriptors = count line, real wallet (A1@0, A2@3) included, stranger never tried |
| The same, wrong plate at 0 only | A2 fills seat 3 by the rule, 2 seatings, subset true |
| The same, wrong plate at 3 only | 2 seatings, subset true |
| Stranger matching no seat, seat 3 matched by no given seed (`--seeds A1,stranger[,stranger2]`) | the warning is printed and true; 2 (or 4) seatings, emitted = count line |
| A1 only (seat 3 unmatched) | `seat 3, letter A: missing`; 2 seatings, 0 descriptors, both named as silent |
| Pubkeys TLV keys seat 3, with Fingerprints TLV | seat 3 is `the card's xpub` in both seatings; 2 seatings, 4 descriptors |
| `--try-seatings 1` | exit 1, "2 seatings exceed the bound 1! = 1 …" |
| `--try-seatings 2` / bare | 2 seatings, same as no flag |
| `@0=<wrong plate>` | whole fills end; `bound: … @3=missing`, 1 seating, 0 descriptors, consistent (as accepted in r3 for the no-TLV case) |
| `@3=<plate 4>` | 1 seating, 2 descriptors |
| `@1=<plate 2>` (outside the group) | the stray's whole fill is kept: 2 seatings |
| `@0=<owner plate>` | no stray; 1 seating, 2 descriptors |

In every exit-0 run, the emitted descriptors equal the count line's figure. No emitted seating fills two seats of one fingerprint with two seeds.

**2. m-r3-1: the mechanism.** The fix is `stray_fills` at `seating.rs:1961-1965`. In the library probes, a stray group never contains an undecided seat. The enumeration equals `count_with(true)` in every case, and seat 0 is the plate in half of the seatings and the stray in the other half. The new row `m12_export_stray_fill_leaves_undecided_seat` pins this. For the residual, see m-r4-1.

**3. m-r3-2.** The property row now runs every case × {TLV, no TLV} × {wrong plate, none}. Under the TLV it skips seeds whose fingerprint is no seat's, which is correct: those seeds have no whole fill to keep. The widened row failed on the RED commit, according to the RED commit's message.

**4. n-r3-1.** `current::wallet_label` (`crates/mr-cli/src/current.rs:104-124`) handles three cases:
- a leading `slot s: ` is relabelled;
- a whole-token `slot s` elsewhere gives `wallet: …`, with the token bounded by a non-alphanumeric character before it and a non-digit after it, so `slot 12` does not match s = 1;
- otherwise the text is prefixed.

The byte slicing is at `match_indices` boundaries, so it is safe. The unit row covers all three cases and the digit boundary. It is used at both refusal sites (`:184`, `:206`).

**5. n-r3-2.** The literal audit is correct for the patterns it names, and it passes on the current source. See n-r4-2.

**6. Secrets.** The fold adds no new output text except `wallet_label`, which re-labels existing refusal texts. It adds no `Debug` derive. A probe run with `--seeds <owner ms1>,<stranger ms1>` had no ms1 prefix (20 characters), no seed-word run, and no `xprv`/`tprv` in its stdout or stderr.

## Gates

Each gate ran once at `e8aa1fb`, with its output captured to `/home/claude/scratch-r4/*.log` and then grepped. nextest is not installed, so the test gate is the CLAUDE.md fallback.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0: **1,179 passed**, 0 failed, 1 ignored. This matches the fold's log |
| `cargo test --locked --doc` | exit 0 |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | exit 0 |
| `bash ci/repro/vendor-freshness.sh` | exit 0, "OK" |
| M12 TRACE rows | **135 names, 135 unique** (109 build, 15 fold, 8 r2, 3 r3) |

**How the 135 were checked.** Each name was taken from every `| M12 |` row, as the field after the phase, with escaped `\|` removed first. For each name:
- `fn <name>(` is defined exactly once under `crates/`;
- the captured workspace log has exactly one `test <name> ... ok`.

That gives **135 of 135**, with 0 missing, duplicated or failing.
