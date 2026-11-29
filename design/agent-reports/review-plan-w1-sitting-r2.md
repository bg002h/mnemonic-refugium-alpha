**⚠ r2: 0C/3I/7M/2N**

# Review r2: W1 phases 1-3 build plan, fold 9971b86ba (head 368747903)

Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), agent type reviewer, medium effort. Scope: `git diff aaa28302a 9971b86ba` and the sections
its hunks sit in. Scratch copy: `git archive HEAD` at `/scratch/cache/r2-w1`, `CARGO_TARGET_DIR=/scratch/cache/target-r2-w1`, cargo 1.85.0.
Fold author: Claude Haiku 5.5 (claude-haiku-5-5) transcribing the Opus 5.5 architect patch (I diffed nothing by hand: the controller's tree check is settled).

## Check 1: I-1..I-10 closure (text against r1 finding and architect ruling)
- I-1 CLOSED (PLAN :334-343 as folded; the `script -qec` leg per ruling). Pty mechanics re-run here: `printf '\n' | script -qec "unshare -rnm sh -c 'mount -t sysfs sysfs /sys && { echo ST-LOG >&2; read a; echo UI >&2; read b; echo b=$? >&2; exit 2; }'" /dev/null` prints ST-LOG, UI, `b=1` (the second read gets EOF; no hang), so one empty line of stdin is enough for the ST-UI-01 plus `mr root`'s EOF; the pty echo `\r\n` precedes ST-LOG, which is why the text says "holds ... exactly once", not "first line": sound. See I-1 below (last-line assertion) and M-1 (spec Run cell says `-qc`).
- I-2 CLOSED in words (S4 harness, §6 bullet 1). The S0 command, run as printed: `no script ancestor`, rc 0; under `script -qec` it prints `script ancestor`, rc 1. Gap: M-2 (S0 never told to run it).
- I-3 CLOSED as ruled: SPEC §11.2 step 3 sentence, legs 15 and 16, TSV rows. Vector recomputed from the vendor wordlist: word 24 of the §9.6 entropy is `swear` (top 3 bits 6); first other word with those bits is `scale`; swapped words FAIL the checksum, entropy equal (so a checksum-free decoder passes); 0 of the 255 others pass. See M-3 (TSV `the prompt again).` still owned by ms_handback_pairing).
- I-4 CLOSED (§6 new bullet).
- I-5 (a),(b) CLOSED; (c) CLOSED in words but leaves a gap: see I-3 below.
- I-6 CLOSED (three rows, counts agree; mutants distinguish, see check 3).
- I-7 CLOSED (legs 11-14).
- I-8 CLOSED in words (`common::mr_bin()`); see M-4.
- I-9 CLOSED (:197 parenthesis; matches the three `ms_net_main_*` rows and `ms_net_signet_warns`; `ms_net_none_silent` inside).
- I-10 CLOSED as ruled (spec §3.1, §5; `ms_made_by_stamp`; leg 17), but the stamp's source is undecided: I-2 below; see M-5, M-6.

## Check 2: commands run as printed
- S0 ancestor check: `no script ancestor` rc 0; under `script -qec` `script ancestor` rc 1 (as the fold says).
- Filtersets (S4's `test(/^rootchild::/) | test(/^(hardening|net|closing|version)::tests::ms_/)`, the units FILTER with `version`, `^start::ms_`): `cargo nextest list --locked -p mr-cli -E ...` starts compiling with no parse error; a planted `test(/^bad(/)` gives `error: invalid regex` at once. They cannot list mr-sitting rows before S4 (package absent).
- `mr_bin()`'s build: `cargo build --locked -p mr-cli --bin mr --message-format=json` rc 0, exactly one `compiler-artifact` with `target.name == "mr"` and a non-null `executable` (the bin). Works as described.
- I-1's `script` leg, with `mr` standing in for `mr-sitting` (cannot run before S4): `printf '\n' | script -qec "unshare -rnm sh -c 'mount -t sysfs sysfs /sys && exec mr --network signet root --letters B --from coins'" /dev/null`, `\r` removed: exit 2 (via `-e`), and the last line is `type your 237 coin flips (H or T), on as many lines as you like, then an empty line to end: mr: coins: give exactly 237 flips (H/T), you gave 0` (the prompt has no newline, so the error continues its line). See I-1.
- Not runnable before the build: `ms_made_by_stamp` (no `version.rs`), I-6's three rows (S22), I-7's legs 11-14 (S16, S22), legs 15-17, the TMUX/STY legs, `ms_sit_start_screen_names` at S6. What the build must show: each row RED for the reason its table cell names, then GREEN.
- I-3's vector re-run (check 1): confirmed. Gate not re-run (settled).

## Check 3: can each new or changed RED row fail for the fault it names
- Leg 15: a checksum-free decoder gets entropy equal (`True`, computed) so it proceeds to ST-PL-15; the leg's "no ST-PL-15 between ST-PL-03 and ST-PL-07", "never ST-PL-04" distinguish it. A decoder that prints ST-BR-04 then ST-PL-07 is caught by "no ST-BR text". Distinguishes.
- Leg 16: same decoder at `verify` prints ST-V-02 where the leg wants ST-BR-04. Distinguishes.
- `ms_verify_root_mismatch`: wrong root passphrase `r` vs an I2 made with the empty one; mask identity passes, child compare must differ. Distinguishes "identity by mask". `ms_verify_key_mismatch`: I2 made with the empty passphrase, `x` typed: catches both "fingerprint not compared" and "passphrase ignored". `ms_verify_hot_mismatch`: same-letter non-child seed: catches "identity by letter". All three exit 101 at S22 as the table says (after I-5(a) `verify` reads I1/I2 then panics).
- Leg 11: independent computation from (entropy, `r`) at B and D; catches the bare-root mutant. Leg 14 alone would not (session and verify share the helper) but leg 11 does. Leg 12/13: catch "fingerprint without typed passphrase" (empty-passphrase run differs). Distinguish.
- `ms_made_by_stamp`: pass-through caught (`ee692025-dirty` must be `00000000`); `EE692025` catches a case-blind check; `ee69202` a length check. A `len == 8 && lowercase-alphanumeric` or prefix-8 mutant passes (M-6). Leg 17: does NOT distinguish "stamp written as is" on a clean checkout (M-5).
- `ms_logger_detected`: TMUX/STY legs distinguish "empty read as set"? The legs set non-empty values only; `TMUX=` empty is not run (the table's Wrong column names it): Minor, M-7.

## Check 4: counts
Recounted from the table (`/scratch/cache/r2rows.txt`, 141 rows): start 9, sit_core 17, verify 14, unit rows 8 (closing 1, hardening 1, hot 1, net 3, version 1, wipe 1), the 13 mr-sitting FILTERs sum 114, mr-sitting non-family 114 (117 table rows less 3 parity family rows), 23 + 1 + 114 = 138, + 40 = 178, TSV rows 860 lines = 859 + header. PLAN :91, §8 :633-657 agree. No stale 110/134/174/18/11 left.

## Findings

### I-1 [fold: architect patch, faithfully transcribed] The `script` leg's "last line" assertion fails against a correct build (PLAN :341-343)
- Text: "its last line is `mr: coins: give exactly 237 flips (H/T), you gave 0`, exit 2".
- Failure: run here (check 2): the prompt `type your 237 coin flips (H or T), ... then an empty line to end: ` has no newline, so the error continues the same line; the last line is the prompt followed by `mr: coins: ...`. A literal equality (or `lines().last() ==`) fails on a correct build, and "never edit the test" sends the builder to STOP.
- Fix text (replace the clause): "and its last line ends with `mr: coins: give exactly 237 flips (H/T), you gave 0` (the coin prompt, which has no newline, precedes it on that line), exit 2". Ran: the output above ends with exactly that string.

### I-2 [fold: architect patch] The source of `mr-sitting`'s commit stamp is undecided, and K23's script cannot be copied as is (PLAN :84-93 S4/S5, :359-361, :411-413; spec §3.1 :92-93)
- S4's skeleton lists no `build.rs`, S5 says "`--version` ... K23's stamp as is" and `ms_cli_args_and_version` now asserts `<stamp>` equals `mr --version`'s. `crates/mr-cli/build.rs` returns `unknown` unless the manifest dir is `<repo>/crates/mr-cli` (`top.join("crates").join("mr-cli") != manifest` -> `None`). A builder who copies it into `crates/mr-sitting` gets `unknown` on every checkout, so that row fails in every clean tree against a correct `mr` (stamp `<hash>`); one who writes `env!("MR_GIT_COMMIT")` with no build.rs gets a compile error; a third reads it from `mr-cli`. The builder must choose.
- Fix (needs a choice; recommended): S4 adds `crates/mr-sitting/build.rs`, K23's `crates/mr-cli/build.rs` with the manifest test changed to `crates/mr-sitting` (same stamp rules: 8 hex, `-dirty`, `unknown`, `cargo:rustc-env=MR_GIT_COMMIT`), and S5's `--version` is `concat!(env!("CARGO_PKG_VERSION"), " (", env!("MR_GIT_COMMIT"), ")")`. The alternative (a `pub const` from `mr_cli`) changes the mr-cli surface and must be named instead.

### I-3 [fold: architect patch] ST-PLAN-W1's plan-value field is not in S1/S2, so S11 must reopen `mr-codec` (PLAN :62-70 S1, :73 S2, :109 S11)
- Spec §2.2 :70 gives `parse(bytes) -> Result<T, FileError>`; S11 now says "the plan value lists each `key A` block's first line, which `plan::parse` records" but S1's skeleton ("the plan value type") and S2's GREEN say nothing of it, no codec row asserts it, and S1's rule "nothing but the three new files and `mod.rs` changes" is for S1 only. The builder writing S1/S2 per their text makes a plan value without it, then at S11 changes a published `mr-codec` type (mr-gui pins mr-codec by rev) with no row, name or round-trip rule (is it written by `write`? compared by the `write(parse(b)) == b` row?).
- Fix text: S1, after "the plan value type": "(which carries `key_a_lines: Vec<u32>`, the first line of each `key A` block, set by `parse`, never written by `write`)"; S2 appends "sets `key_a_lines`"; S11 keeps its text with "`plan.key_a_lines`". The field name is a choice; any name is fine if fixed in S1.

### Minor
- `w1-plan-r2-m1` PLAN :334-343 uses `script -qec` but spec §18.2 :1446 (unchanged, copied verbatim to TRACE) says `script -qc`: say in the plan that `-e` is added to the spec's command.
- `w1-plan-r2-m2` The S0 check is labelled "S0 check" (PLAN :89, :499) but S0 (:60-62) runs "the tool checks of section 1" (:33), which the fold did not extend; and S4 says "the binary never started under a `script` ancestor" without saying whether the harness asserts it. Add the command to :33 and say "the harness fails at start if it finds one".
- `w1-plan-r2-m3` TSV the line `the prompt again).` (12.1) is still owned by `ms_handback_pairing` ("no prompt printed") while its first half moved to `ms_verify_key_match`; leg 16 asserts ST-V-01 again.
- `w1-plan-r2-m4` `common::mr_bin()` "builds `mr` once per test process" is once per TEST under nextest (one process per test): ~170 nested `cargo build` runs serialised on the build lock; use a `OnceLock` plus a `--workspace` pre-step, or say the cost is accepted. S4's harness inventory (:87-89) omits `mr_bin()` though S4's `ms_cli_args_and_version` needs it.
- `w1-plan-r2-m5` Leg 17 (PLAN :451) cannot tell "stamp written as is" on a clean checkout (the stamp is 8 hex there): only a dirty or tarball build fails it (the builder's pre-commit GREEN run does, CI does not). Say so, or give `sit` a stamp seam.
- `w1-plan-r2-m6` `ms_made_by_stamp` (:411-413) lacks `zzzzzzzz` (8 non-hex) and `ee6920251` (9 hex): a `len == 8 && lowercase alphanumeric` or take-8-prefix mutant passes.
- `w1-plan-r2-m7` `ms_logger_detected` runs `TMUX=/x` and `STY=1.x` only; its Wrong column names "`TMUX` empty read as set" but no leg sets `TMUX=` (empty); legs 13 and 15 do not give the answers at ST-PL-12 and the passphrase prompts after the good words.

### Nit
- `w1-plan-r2-n1` Table Wrong cells of `ms_sit_handback_atomic`, `ms_sit_plate_mistyped`, `ms_verify_key_match` do not name the mutants of legs 17, 15, 16.
- `w1-plan-r2-n2` Spec :92 still reads "`(<commit8>)`" for `--version` before the new sentence says `-dirty`/`unknown` can appear.

Fold origin: 3 I, 7 M, 2 N all sit in text the fold added or changed (the architect patch, transcribed without deviation per the controller's tree check; m1 touches an unchanged spec cell). Previous round fix author: Claude Haiku 5.5 (claude-haiku-5-5) transcribing Claude Opus 5.5 (claude-opus-5-5).

0C / 3I / 7M / 2N
