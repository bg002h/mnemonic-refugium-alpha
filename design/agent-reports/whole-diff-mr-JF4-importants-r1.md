# Whole-diff review: JF4 batch I-1 (R4-1, `export` says how a scan hit becomes a spend), r1

Reviewer: independent adversarial reviewer (did not write the code).
Scope: RED `8da870b`, GREEN `7811dfb`, docs `4c3a248` on
`claude/project-thread-o0042a` (HEAD `5bb4eea`); toolkit manual `780a78c`
(`docs/manual/src/40-cli-reference/45-mr.md`). Merges `01f0b52`, `5bb4eea`
and `821b5be` touch no export code: `git diff 7811dfb HEAD -- crates/mr-cli/src/export.rs crates/mr-codec/src/export.rs`
is empty, so no conflict was resolved wrongly.

Verdict: **C=0 I=0 M=7 N=7**

## What was verified, and how

- **Builds and gates.** `cargo test --locked -p mr-cli` was run on 21 test
  binaries: jf4, jf3, jf2, jf, jf_wrong_seed, all m12_*, m15_offline,
  pe_items, m1_cli and flag_coverage. All pass, with 11/11 `jf4_1_*` rows.
  `m13a_fold_r5` `single_writer_*` passes (2/2). `cargo fmt --check` and
  `cargo clippy --locked -p mr-cli -p mr-codec --all-targets -D warnings`
  are clean. The diff adds none of the banned tokens (`/proc/`, fd types,
  `print!`, `dbg!`, `Command::new`, `libc`, `include!`, `extern "C"`,
  STD*_HANDLE and the rest). The heir-file write path is unchanged: only
  `quick_calls` gains its `spend` argument, and the new lines go through
  the same `Report`.
- **RED is not vacuous.** At `8da870b` in a scratch worktree, all 10 RED
  rows fail, each at its own assertion (chain text missing, no
  HIT_TO_MEMBER after READ_RESULTS, `spend_lines(..).remove(0)` on an
  empty list). The 11th row, `jf4_1_spend_line_hot_child_runs`, also fails
  when run against the RED build (line 450, no line). The TRACE rows
  (3991-4001) match the 11 test names one to one.
- **(1) Chains.** `eval::Member::chain` = 2·(S·e + s) (eval.rs:651).
  `render_member` (render.rs:169-172) sets every key's use site, the Liana
  internal key included, to `/<c;c+1>/*` from the same `m.chain`, so the
  label and the descriptors cannot disagree. Checked on the real binary
  and in scratch rows:
  - wsh owner-heir with 17 slots: member (1, 0) is chain 34, as in J3's
    `…/34/5`.
  - two-slot cards: (1, 1) is chain 6.
  - tr Liana: (1, 0) is chain 2, internal key `…/2/*`.
  - wsh 3of5-2heirs (two-chunk card).
  - HOT, the r21 hot child, and keyed cards (Pubkeys TLV).
  - `--try-seatings` seatings.
  - a template typed in reversed numbering (`@i=` is stored numbering in
    both `export` and `member`).
- **(2) `unspents[].desc`.** In Core, `scantxoutset` builds each entry's
  `desc` with `InferDescriptor(script, provider)`. The provider is the one
  the scan objects were expanded into, so it holds each derived key's
  origin, `[fp/…/c/i]`; that holds even for an origin-less xpub, whose
  origin is its own fingerprint plus `/c/i`. `listunspent`'s `desc` on the
  imported watch-only wallet is the same. "The last two steps are /C/I"
  therefore holds for wsh, the tr leaves and the Liana internal key. The
  NUMS internal key is the exception (N3). The checksum follows the whole
  descriptor and does not affect the path.
- **(3) Runnable.** The printed lines were filled in only at the capitals
  and run through `mr member`. Each one exited 0, and its `--for-spend`
  JSON `desc` equals the receive descriptor that `export` lists under the
  same member and seating tag. Cases run (scratch rows and the CLI):
  - J3's owner-heir repro.
  - plates in groups (spaces, hyphens, unquoted), upper case, `@0=`-bound,
    `--keys-file` with bound or split lines.
  - three seeds given in mixed order: `--seeds "GIVEN_SEED_3,GIVEN_SEED_1"`,
    seed 2 left out.
  - two cards with `--card`, each line naming its own card's GIVEN_SEED.
  - a Spanish `0x00` plate read by `language_fold`: the line gets
    `--seed-language 1=spanish --accept-seed-language 1`, renumbered when
    an unseated seed comes first.
  - the r21 hot child given as its parent, as the declared child
    (`--child`) or undeclared.
  - keyed cards.
  - `--try-seatings` per seating.
  - signet, regtest and mainnet.

  `member` accepts every printed flag. A seed's words go inside the double
  quotes as printed. Export refuses records (`record 1: export takes mk1
  plates as keys`), so a key's text is always a plate.
- **(4) No secrets.** Seeds appear only as `GIVEN_SEED_n`. The language
  flags carry only the list's token. The snapshots carry plates, the card
  and placeholders only.
- **(5) Fish-safe.** The line has no `$`, `(…)`, heredoc, `<…>`, glob or
  `'` (a `'` could only come from a record, and export takes none).
  Unquoted words are bech32 card strings, flags and capitals. zsh and fish
  are not installed, so these two shells were judged by syntax.
- **(6) Network.** The line repeats the run's network: `testnet`, `signet`,
  `regtest` and `main` were all checked.
- **(12) Regressions.** The `--try-seatings` stems are byte-identical
  (`stem()` was refactored over `stem_inputs`). The block is bounded: one
  line per card×seating, so `--exhaustive` adds lines in the tens, not per
  member. Under `--history` it is printed once on stdout, after the
  history outputs, and once in the heir file, after READ_RESULTS. Export
  has no `--json`.

## Critical

None.

## Important

None. In J3's scenario the heir now reads `member (1, 0) …: chain 34,
change chain 35`, the hit-to-member text and a line that runs as printed.
The I1 friction is resolved.

## Minor

**M1. The spend line carries a prefix that is not part of the command, and
nothing says to drop it.**
- Where: `mr-codec/src/export.rs:370` (`spend_line`) and :365
  (`SPEND_LINE_HOW`: "run the spend line below …, as one line").
- What is printed: `spend from [card 3544e342]: mr member …`.
- Failure: an heir who copies the whole "spend line" runs `spend from
  [card …]: …`. bash and fish answer "command not found"; zsh stops first
  on `no matches found: [card`. Nothing is lost, but this is the
  non-technical heir the fix is for.
- The jf4 rows strip the prefix themselves (`spend_lines`), so "runs as
  printed" is tested only after that edit.
- Fix: say "the command after `spend from […]: `", or print the tag on a
  line of its own.

**M2. The hit-to-member text is ambiguous whenever two listed descriptors
share a chain number.**
- Where: `mr-codec/src/export.rs:361` (`HIT_TO_MEMBER`).
- (a) Bundle and discovery accounts use chains 0 and 1. A discovery hit
  `[b74f01fe/44h/1h/0h/0/5]` reads as "chain 0", member (0, 0). The text
  relies on the implicit "after the seat's origin path"; only the last
  clause of SPEND_LINE_HOW mentions bundle and discovery accounts.
- (b) With `--try-seatings`, or several cards, several member lines read
  the same chain. On the no-fingerprint, shared-path cards where
  `--try-seatings` is used, the hit's `desc` holds `[<fp of the account
  tpub>/C/I]`. `export` prints no such fingerprint, so the heir cannot
  tell from the hit which seating's line to run.
- Failure: the wrong spend line imports a wallet in which `listunspent`
  shows nothing; it is confusing, but no funds are at risk.
- Fix: one sentence: "a hit belongs to a member only when its keys carry
  a seat's origin ([FP/499h/…]); with several seatings or cards, run each
  line's `mr address` at index I and match the hit's address".

**M3. The heir file now embeds the card and every keyed plate, and neither
the privacy text nor E54 says so.**
- Where: `mr-cli/src/export.rs:1035-1058` and :1253;
  `mr-codec/src/export.rs:408` (`PRIVACY`).
- Before, the file held the descriptors of the epochs in range. It now
  also holds the canonical `mr1` strings and, on an owner's plate run,
  every mk1 plate: the content of PR 31's "sealed" bag, in clear.
- So `PRIVACY`'s "It covers only the epochs above: the card and `mr
  export` remain the recovery" is no longer accurate: a reader of the file
  can rebuild every epoch through 7610.
- The xpubs were already in the descriptors, so the extra exposure is
  modest, but it should be recorded. E54 choice 6 discusses only "needs
  no `mr` tool".
- Fix: owner choice; amend `PRIVACY` and the spec's heir-file text, or
  withhold the card strings from the heir file (use `MR1_CARD` there).

**M4. `GIVEN_SEED_n` cannot be resolved by someone reading the heir file
later.**
- Where: `mr-cli/src/export.rs:1830` (`given_seeds_flag`) and the heir
  file's rule line (`rule: @0=plate 1, @1=seed 1`).
- The file is "pre-exported" and read long after the run. Seeds are never
  echoed, and neither the rule line nor the spend line names seed n's
  letter or fingerprint.
- Failure: if the owner made the file (`--seeds "OWNER,HEIR"`), the heir
  cannot tell what GIVEN_SEED_1 was, and that line has no `--keys` for the
  seats the heir holds only as plates.
- The `--try-seatings` stem already prints `seed 1 (a18436a0)`.
- Fix: name each GIVEN_SEED_n's letter and fingerprint (public, E47) on
  the line or in the rule line.

**M5. Choice 8 is confirmed: a `--child`-dependent line can fail as
printed, and it is not flagged.**
- Where: `mr-cli/src/export.rs:1035-1058`.
- Case: r21 card without fingerprints; seeds `H, child, A′`, where A′ is
  a stranger whose child 24/0 also has letter K; plate 0; `--child
  2=A/24/0`.
- Seating 2's line, `--seeds "GIVEN_SEED_3,GIVEN_SEED_2,GIVEN_SEED_1"`,
  exits 1: `seat @1, letter K: child 24/0 of seed 1 and seed 2 both have
  this letter: rerun without the one that is not this card's`.
- Every other `--child` case that was run (declared or undeclared, with or
  without fingerprints) passes and gives the same descriptor. E54's "may
  be refused" is honest.
- Fix: since export knows which seating used a declared child, the line
  could carry a note ("member takes no --child: if refused, drop the seed
  it names").

**M6. The spend line has no paste guard, unlike the call lines.**
- Where: `mr-cli/src/export.rs:1943` (`spend_command`).
- Size: each bound 2-string plate adds about 225 bytes. The 3of5 heir
  line is 1,643 bytes. With MAX_SEATS = 32 (`header.rs:113`), a template
  of about 17 or more keyed seats, or a long keyed card, passes 4,095
  bytes. That is the point where the call-line text warns that dash cuts
  a pasted line.
- The call lines get "do not paste it: `grep '^printf '`…". The spend line
  gets "as one line" only.
- Fix: the same advice (`grep '^spend from ' FILE`, then save the command
  to a file), or `--keys-file KEYS_FILE` when the line is long.

**M7. The tests do not cover the new pieces the fix relies on.**
- Not covered by any row:
  - `language_flags` (flags present, renumbered to the line's seeds).
  - the omission and renumbering of an unseated seed.
  - `bound_key`'s normalisation (plates in groups or upper case,
    `@i=`-bound input, `--keys-file`).
  - the per-member equality of the spend line's descriptor with the one
    `export` listed: the rows compare one key fragment, not the
    descriptor.
- Misnamed row: `jf4_1_spend_line_seats_renumbered` (TRACE 3997) gives
  seeds 1 and 2 in order, so nothing is renumbered.
- All of these behave correctly when run by hand (above), but a
  regression would go unseen.

## Nits

**N1.** A run given `--accept-seed-language 1`, with no `--seed-language`,
whose seed is also read by `language_fold` prints `--accept-seed-language
1 --seed-language 1=spanish --accept-seed-language 1`. The line still runs.
`export.rs:1878-1906`.

**N2. Dead allowances for records.**
- `bound_key`'s safe set admits `[]/'` for records, but export refuses
  records.
- E54 choice 4 says keys "parsed as plates or records".
- The `@i=PLATE_n` fallback is in practice unreachable. If it were
  reached, SPEND_LINE_HOW does not say how to fill PLATE_n.
- `export.rs:1912-1935`.

**N3. Two loose phrases in `HIT_TO_MEMBER`.**
- "Of `listunspent` after the import": in a quick run nothing has
  described an import at that point.
- "Whose keys read [FINGERPRINT/…/C/I]" is not true of a NUMS internal
  key, which is bare hex. The leaf keys still read so.

**N4.** The heir file's title (`export.rs:894`, "a fallback that needs no
`mr` tool"), the `--heir-file` help (`export.rs:77`) and the manual's flag
table (45-mr.md:1756) still say the file needs no `mr`. This is the spec
erratum E54 choice 6 asks for; it should be tracked in FOLLOWUPS by name.

**N5. Small differences between the manual and the output.**
- The manual writes the fallback as `@0=PLATE_1`; the code prints
  `"@0=PLATE_1"`.
- The worked example (45-mr.md ≈1890) elides the new block.

**N6.** The spend block sits between READ_RESULTS and the cautions
SUCCESS_FALSE, the parse-error line and CONFIRMED_ONLY
(`export.rs:2638-2641`). An heir reads "run the spend line" before "never
read `success: false` as empty". The fix list said "after READ_RESULTS",
so this is faithful to it; placing the block after the cautions would read
better.

**N7.** With 10 or more seeds, replacing `GIVEN_SEED_1` text-wise also
hits `GIVEN_SEED_10…`. Zero-padding, or a delimiter such as
`GIVEN_SEED_1_`, avoids it. This is an edge case.

## Owner choices in E54: honesty and completeness

- Choices 1-5 and 7 are accurate.
- Choice 6 is incomplete: M3, the card strings and plates now in the file.
- Choice 8 is accurate: M5 reproduces the refusal it predicts.
- Choice 4 wording: N2.
- Spec citations L13122, L12937, L13134, L13159 and L5609 verify at
  `ec19065`, which is an ancestor of RED.
