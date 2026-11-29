# Whole-diff re-check: spec PR 31 build minors fold (`f49c1b672`, toolkit manual `b6a0136`)

Reviewer: independent adversarial re-check. Read-only on source; mutation runs were done in a scratch worktree (removed).
Base reviewed: `git diff cbb1fac26 f49c1b672` + `git -C mnemonic-toolkit show b6a0136`. Spec cites are to the build base `7b70fbf` (the spec file at the worktree head has since moved ~+50..137 lines; the quoted texts are unchanged).

## Verified claims

- **M-1** (`kits.rs:1775-1782`): `card_counts` is now `filled.iter().any(keyed || (card.fingerprints && fp != Some(00000000)))`. This matches spec §1a (base L3795 / head ~L3845) "the card counts here only when it carries a fingerprint, or a Pubkeys TLV xpub, of a seat the kit's seeds fill", and agrees with `seat_key_lines` (kits.rs:1980), which drops a zero fingerprint the same way. No other site still uses the old expression (grep). Mutation: with the old expression restored, `pr31_create_passphrase_note_zero_fingerprint_seat` FAILS (pr31_heir_cards.rs:979). The test would catch a regression.
- **M-2** (`guard.rs` match on `(closed_holder, loose_holder)`, `kits::seed_holder_kinds`, `create.rs`): wording per holder follows spec §6 (base ~L9608 / head L9724-9728): the spec's primary clause is the `mr verify MR1_CARD ... at their kit` form, with "(for a holder whose card is sealed or with an executor, "its holder compares ...")" as the alternative. The creator is a holder with a loose card, so counting them as loose matches the spec (the spec's passphrase text has no "creator aside"; the typed-letter print already counts the creator the same way, spec §5c L6545). Seeds held by no role give `(false,false)` and so the card form, the same as before (`held_only_by_closed_heirs` was false on an empty holder set). Mutation: with the match collapsed to `(true, _) => closed`, `pr31_create_checklist_passphrase_clause` FAILS (pr31_heir_cards.rs:877, prints the seat-only form for a creator+sealed-heir seed). The reworked test pins all three cases (sealed-only, mixed, open) and would catch the regression. Not seen failing at RED, but I saw it fail under mutation, so it is real.
- **N-1** (`seatkey.rs`): the path form is right. The spec's Refugium path is `m/Pr'/coin'/(32·r + i)'` (spec L88, L1856, L4035; code `card.rs:252` writes `32*round + seat`, and `card.rs:616` reads back `last % 32 == i`). `Pr` is `layout::PROVISIONAL_PR = 499` (layout.rs:231), so `convention_last` follows the convention and keeps the provisional value only in `layout`. Seat `i` is the stored seat, so typed numbering "(typed @j, letter L)" is unaffected, and `pr31_seatkey_line_round_trip` (typed line `seat @0 (typed @1, ...) m/499'/1'/0'`) and the 25 `pr31_heir_cards` rows (create to verify round trips, hot line included) pass. A path off the convention is left to the xpub check, so the explicit-path `upgrade` form `m/48'/1'/0'/2'` still parses. Mutation: with both new checks disabled, `pr31_seatkey_line_seat_follows_path` FAILS (pr31_seatkey.rs:176). Hot words validated against `create`'s own text (`kits.rs:1973`, `child_text` is `<len>/<i>`).
- **N-5** (`verify.rs:473-499`): `take(MAX+1)` then a length check; exactly 1 MiB passes and one byte more is refused. Errors name only fixed text (no path, no file content, `Utf8Error` mapped to fixed text), so no secret reaches an error or Debug. `/dev/zero`-style endless files stop at the cap. `pr31_verify_seat_lines_file_size_cap` passes. The single-writer scan `m13a_fold_r5_single_writer_source_scan` and `..._scan_bites` PASS on this tree: the scan looks for writes to fd 1/2, and a `File::open` for reading does not match it.
- **N-6**: `pr31_upgrade_hot_child_warning_sealed_heir` passes (25/25 of the file).
- **N-7**: I re-parsed all 8-column TRACE rows (escaped `\|` kept, RETIRED skipped) at `cbb1fac26` and `f49c1b672`. The delta is exactly +4 (M10a P+1 -> 260, M11 P+1 -> 256, M13a O+1 -> 329, M13b W+1 -> 184), the four new rows; the per-phase rows of the counts table (260/256/329/184 with the D/P/W/O/F/V/A columns I checked) agree with the parse, the phase rows sum to 1,727, and the Total column P 434 / W 76 / O 357 equals the old 432/75/356 plus the four. No new duplicate row name (the one duplicate is the old JF3 one).
- **N-3 left**: true. The spec quotes the digest line with a bare "§5c" ("... and by the heir once it is opened, §5c)", base ~L9747); the code prints the quote.
- **N-4 left**: true. The bag line's "mk1 plates above" under "mk1 plates: none" needs a sealed heir with every seat held; `heir_tests` (kits.rs:1573) refuses that (`HeirEverySeat`, same `card.covered(r)` set that gives `mk1`, kits.rs:1188-1190), and an executor-mode heir has no bag (kitrun.rs:285 is under `kit.bag`).
- **Manual `b6a0136`**: three hunks, all about the fixer's changes (file cap, seat/path and hot-words refusal, per-holder passphrase step); no unrelated hunks. The text matches the code (1 MiB, `m/499'/<coin>'/<32r + i>'`, "hot child <len>/<i> of seed <P>, letter <C>", the joined clause "for a holder whose card is sealed or with an executor, the holder compares ..."). No flag changed, so flag-coverage is unaffected (I did not run the manual lint).

## Critical

None.

## Important

None.

## Minor

None.

## Nit

1. **Unspec'd build choices not logged** (`design/FOLLOWUPS.md`, entry `mr-spec-pr31-build-residuals`-style "What:" item (10); fold touched only items (3) and (5)). The 1 MiB `--seat-lines` file cap (verify.rs:473) and the new refusals (seat number against the path's `32r + i`, hot-line words) are not in the spec (spec L12022-12050 has no cap and names no such malformed-line rule). The repo convention is to list build defaults "for the spec thread to quote or change"; item (10) should gain them. Failure scenario: none functional; a spec reader finds a refusal the spec never named.
2. **TRACE row text stale** (`design/TRACE_mr_v0_1.md` ~L4540, row `pr31_create_checklist_passphrase_clause`): the row still reads "held only by a sealed or executor-mode heir ends ...; held by an open heir, the `--keys` form" and does not mention the mixed-holder case that the test now pins (only the log note below it does). The row is one rule = one test row, so the row text should carry it.
3. **Joined text is the fixer's own** (guard.rs:2418-2422): the second clause is the spec's quote with "its holder" changed to "the holder" (`replacen`). That is needed to read, and FOLLOWUPS (5) says so, but it is not the spec's quoted words; if the spec thread wants verbatim quotes it must rule. No action for the build.
4. **Manual hunk wrap** (`45-mr.md`, the "`<lines>` is a file (read up to 1 MiB; a larger one is refused), or the" line is ~100 columns against ~70 elsewhere). Cosmetic; lint does not gate it.
5. **Secret hygiene, pre-existing and unchanged in kind**: `read_capped` returns the file bytes in an un-zeroized `Vec`/`String`, as `read_to_string` did; kit notes can carry a word-1 letter line. Not new, not echoed anywhere.

## The `m13a_fold_r5_ten_languages_nfc_nfkd` failure under load

I found no timing dependence. The test is `guard(&every_verb_cases(), &language_shapes())` (m13a_fold_r5.rs:58; `guard` in `m13a_guard/mod.rs:440`): it spawns 16 scoped threads that run `mr` as child processes and asserts exit code and no secret piece in the output. There is no clock, sleep, timeout, `Instant` or ordering assumption in it or in `m13a_guard`/`m11_common::mr`; the shapes and the "shown" check are deterministic. Alone I ran the whole file twice: 22/22 pass (67 s on the first run with a quiet box, 133 s on a second run under the other agent's load). The only load-sensitive paths are (a) `Command::output().expect("run mr")` panicking on a spawn failure (EAGAIN/ENOMEM with 16 threads x parallel nextest processes) and (b) an `mr` child killed by a signal. Neither is a test flake of the test's own making, and neither can be told apart without the failing output. I cannot say it is a real flake risk or rule one out; if it recurs, capture its stderr (which `fails.join` prints: "accepted" vs "pieces shown" vs a spawn panic) before judging. It is unrelated to the PR 31 diff (that file's rows and the `mr` code paths it exercises were not touched by `f49c1b672` beyond the two seat-key changes, which the language shapes do not reach).

## Method note

The shared `CARGO_TARGET_DIR` uplifts `target/debug/mr` for whichever worktree built last; after my scratch-worktree mutation runs the first pr31 run used the mutated `mr` (two pr31 rows failed spuriously). I cleaned `-p mr-cli -p mr-codec` and re-ran: `pr31_heir_cards` 25/25, `m11_verify` 32/32, `m13a_fold_r5` 22/22, `pr31_seatkey` 3/3 on the real tree. The scratch worktree is removed; `/home/claude/refugium-pr31` is unmodified.

## Verdict

GREEN — 0 C / 0 I / 0 M / 5 N
