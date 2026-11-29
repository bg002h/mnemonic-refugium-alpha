# Whole-diff review r1, slice S1 (Opus): FIXED excision build (mr #146 head afac5572, toolkit #139 head 6a87fd21)

Lens: executed advice + design/threat (class A+B). Own binaries: head afac5572 at
/scratch/cache/fx-wd/s1-target, base 674b7b10 at /scratch/cache/fx-wd/s1-base-target.
First review round (r1): no previous fix commit, so 0 findings come from a fix commit.

## Findings (appended as found)

### M1 (Minor) toolkit 45-mr.md: "The migrate-on-spend advice is printed on every run" is false
`docs/manual/src/40-cli-reference/45-mr.md@6a87fd21` (the `mr member --for-spend` paragraph, diff hunk `@@ -2332`, new L2299). The build reverted the FIXED-era sentence ("printed for a non-compromised member with an epoch axis") to the pre-FIXED 66f99509 sentence, which was already wrong. Run: QMSF card (`mr1lva6rqsqzs3rz7g65...`, set id 85a1f858a1609aec), `mr member <card> --network regtest --epoch 0 --slot 0 --height 973352 --time 1793000000 --for-spend --seeds "$A,$H" --compromised` exit 0 and prints no "migrate on spend" line; `crates/mr-cli/src/member.rs:708-722` prints it only `!a.compromised && ev.axis().has_axis()`. The same chapter (L~4262) says an epoch-less card prints no migrate-on-spend line, so the chapter contradicts itself. No wrong card or command follows. Fix wording: "The migrate-on-spend advice is printed for a member with an epoch axis, except under `--compromised`."

### N1 (Nit, known) the clap tip for the removed flag names `--accept-anchor`
`mr create <QMS args> --accept-creator-cannot-spend` and `mr upgrade --accept-creator-cannot-spend` exit 2 with the spec's first line, then "  tip: a similar argument exists: '--accept-anchor'". Followed literally (same QMS command with `--accept-anchor`): exit 1, the W-LOUD refusal and its why line, no card. Conformant with §7 *The argument parser's errors*; already filed as spec r1 N-2 (`design/FOLLOWUPS.md` `fixed-excision-spec-r1-minors`). Recorded only to confirm it was executed.

### N2 (Nit) stale W-LOUD comments and an empty kit-note line on the library path
`crates/mr-codec/src/kits/refuges.rs:624-626` still says "or W-LOUD's warning text" and pushes `x.text` for every creator refuge, which is now `String::new()` for a W-LOUD refuge (`:698-699`): a library caller of `kits::build_kits` that ignores `creator_refusal` gets an empty line in the creator's notes. `kits.rs:1734-1735` ("W-REGROW's and W-LOUD's warnings are in `Kits::warnings`") and `api/typed.rs:94-95` ("W-LOUD's texts print ... in the creator's kit notes") are stale. Not reachable through `mr` (run refuses at `app/create.rs:3893` before any print or `record_kits`). Fix: filter `x.regrow` at refuges.rs:626 and reword the three comments.

### M2 (Minor) toolkit chapter omits §15 items 5 and 6's holder guidance
`45-mr.md@6a87fd21` W-LOUD paragraph (new L3586-3592) drops "`upgrade` takes the flag too" but does not add §5c's "`upgrade` takes no root, so an `upgrade` whose creator holds no seat of a refuge is refused" (spec L16129-16130), nor "The check reads the roles as given: a seed listed under the creator counts as the creator's, so list a seed whose plate the creator will hand over under the role of its holder" (L16130-16132, item 6). With the override gone, item 6's sentence is the only guard against the one input class that still builds a refuge its creator cannot spend (QMS with `--role alice=creator:A,H` when H's plate is bob's: exit 0, set id 85a1f858a1609aec, run above); W71 settles that no plate check is added, so the manual is where a holder learns it. Spec item 12 lists only the changed-text lines, so this is not an unmet guarantee. Fix: after the W-LOUD block add "`upgrade` takes no root, so an `upgrade` whose creator holds no seat of a refuge is refused. The check reads the roles as given: a seed listed under the creator counts as the creator's, so list a seed whose plate the creator will hand over under the role of its holder."

### N3 (Nit) toolkit 45-mr.md new L3620: "and empty otherwise; The spending paths" (capital after `;`; the deleted clause left it). Use ". The spending paths".
### N4 (Nit) toolkit 45-mr.md new L3667: "The key `fixed` is refused so, as an unknown block key." reads oddly; "A `fixed` line is refused the same way, as an unknown block key." 

### N5 (Nit) what `scripts/prove-fixed-excision.sh` proves
Run on my head build: 11 PASS, 0 FAIL; on my base build (674b7b10): 3 PASS, 8 FAIL, as the build report says. It proves, on QMS (regtest) only: W-LOUD exit 1 with the main line and why line last and no override, the flag exit 2 on `create` (position 24) and `upgrade` (bare, position 2, which clap reports before any md1 check), help without the flag, a `fixed` line exit 1 with item 2's text, the no-creator remedy, and one set id unchanged. It does not run an `upgrade` W-LOUD refusal, an `upgrade` the creator can spend (`alice=creator:H`), or a W-REGROW pass; the suite covers those (`w14s2_wloud_upgrade`, `w14s2_stdout_tables`, `w14s2_at4_bare_creator_runs`, `w14s2_wloud_wregrow_mixed_order` PASS in my run). Note it in the script header's "does not cover" line.

## What I executed (head afac5572 unless noted)

- `cargo nextest run --locked --workspace` (own target): 4470 run, 4470 passed, 34 skipped, rc 0; no test named `*w14s2_fixed*`. The implementer's regtest log `/scratch/cache/fixed-excision-build/final2-1334/regtest-run.log` shows `m14_regtest_migration_per_member` PASS (31/31).
- Spec §15 postconditions: `git diff --quiet d04e90c9 -- handout.rs fold_j_pages.in <2 snaps>` rc 0; `git diff --quiet 5ed5b66f -- <2 allowlists>` rc 0; `git grep -n w14s2_fixed -- . ':!design' ':!scripts/plan-gift-excision-gate.sh'` finds nothing.
- W-LOUD (QMS, `alice=creator:A`): exit 1; stdout only the template and tip lines (no card); stderr ends with §5c's main line and item 3's why line, no "override:". The typed API drops the minted card on failure (`api.rs:218-225`), and `record_kits` runs after the refusal (`app/create.rs:3893` vs `:4004`).
- Removed flag: after a `--role` value (pos 24), first (pos 2), between `--role` and its value (pos 5), `upgrade` (pos 2): all exit 2 with "unexpected argument at position <p> (not echoed)", no "takes one value" clause (item 14). `--accept-creator-cannot-spend=true` prints "unexpected argument (not echoed)" with no position, the same as any unknown `--x=v` (`--nosuch=1`), pre-existing, not this diff.
- `fixed` lines: in block 1 (line 9), with a value and leading spaces, after a comment line, twice: each exit 1, no stdout, item 2's text at the right line and block; `name` twice before `fixed` is refused first; `eternal` refused the same way.
- Remedies: the trailing-colon, creator-with-other-role and no-creator texts printed word for word as §5c item 5.
- No change for an input that never used FIXED: QMSF (`alice=creator:A,H`) base vs head, stdout and stderr diffed: one line differs, the closing checklist's migrate item (now spec 8b41e843's text); set id 85a1f858a1609aec and digest b52e3de99162f8a2 the same. The only logic change in `build_kits` is `loud && !accept` to `loud`, so no input refused before is admitted and none admitted before without the flag is refused.
- Printed commands followed: the kit's `mr verify MR1_CARD --network regtest --digest b52e3de99162f8a2` (passed, rc 0); `mr member ... --for-spend` (DESTINATION "the address `mr address` gave", migrate line) and with `--compromised` (no migrate line); `mr address` at height 1259000 refused for its deadline and printed "to hand out a member of this slot, take its epoch from `mr current <card> --shape 0 --network regtest --height 1259000 --time 1793000000 --lead L --slot 0`"; run as printed with L = 1y: rc 0, epoch 2.

## The one question

Yes, within what I could run: the build implements §15 faithfully and I found no wrong card, seat binding, address, unlock date or failing printed command. The framing hides no C-class gap. One route still builds a refuge its creator cannot spend: roles read as given (a seed listed under the creator whose plate the creator hands over). W71 settles that, and the spec's guidance sentence is missing from the manual (M2).

C / I / M / N: 0 / 0 / 2 / 5
