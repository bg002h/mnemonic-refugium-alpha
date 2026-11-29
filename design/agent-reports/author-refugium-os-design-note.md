**⚠ PUSH INCIDENT: origin master was fast-forwarded 4e927cc7 -> b67d32c0 (this branch's two commits) by mistake; NOT reverted, needs the coordinator's decision. Also 5 Important findings (I1-I5): B17 root-mode parity gap, day-0 signer check bypassed, `mr child` in printed kit notes, `-loadblock` skips out-of-order blocks, B9 vs no-NIC conflict.**

# Report: author the refugium-os umbrella design note (W1 `mr-sitting` chapter)

Author: Claude Opus 5.5 (claude-opus-5-5), agent type implementer. Date: 2026-11-15.
Brief: coordinator `briefs/author-refugium-os-design-note.md`. Worktree `/scratch/cache/wt-mr-refugium-os`,
branch `design/refugium-os` from mr master 4e927cc7.

## Progress log (appended as I go)

- Read brief, repo CLAUDE.md/AGENTS.md, brainstorm B1-B26 + N1-N5 + W1-W6.
- Read recon reports (setup-workflow, offline-distro, satellite-usb); B27 appeared mid-task (mr-sitting in the mr workspace by path) and is cited.
- Ran `mr root|child|create --help` (mr 0.1.0-alpha.1 4e927cc7); read spec §5c root mode L14600-14909, §5c history/wipe/order L15040-15140, §7 create root mode L27832-27979, mr root/child L30316-30437, keys-file grammar L26800-26900; DN §2.8, §3.6, §3.7.
- Arithmetic: committed script `design/refugium-os-tools/entropy_arith.py`, output quoted in the note.
- External checks: BIP-39 (bitcoin/bips master, fetched), BIP-32/85/93 local copies, Core master 64a7c7cbb9 src (`-loadblock`, `LoadExternalBlockFile`, `contrib/linearize`).
- Finding (Important): `-loadblock` passes no unknown-parent map, so out-of-order blocks are skipped (validation.cpp L5081-5086, L5150): W4 must ship height-ordered files (Core's `contrib/linearize`), not raw blk*.dat.
- Finding (Important): `mr child` commands are printed into every root-mode kit's notes (mr-codec kits/refuges.rs L688, root_procedures.in 48 hits): B16 removal must reprint them for `mr-sitting`.
- Finding (Important): B17 cannot reach root-mode parity: `create` without `--root` has no public input naming a root's letters, so kits/report/T11m/later-cards line of root mode are lost; needs a new public create input (must-decide).
- Finding (Important): helper-derived keys bypass the spec's day-0 signer check (keys exported from signers, T20c/T20r); it must move (must-decide).
- Note committed 7d390668 (`design/DESIGN_refugium_os.md`, `design/refugium-os-tools/entropy_arith.py`).
- Gate run once to a file: trace-quote-check exit 0 (0 new), code-docs-check(.test), run-decision-test exit 0; arithmetic script re-run identical. No code changed, so the cargo jobs were not run (nothing they test moved).

## Decisions taken (technical, with reasons; full text in the note)

1. W1 form = full-screen TUI on the alternate screen, line mode when not a TTY (§2.2): no clipboard API (B4), zeroizable buffers (vs Slint SharedString), no scrollback, cleaned spawn env, piped parity tests.
2. Drawn (ordinary lettered) seed = letter (4) ‖ 252 holder bits, identical to the hand procedure (§2.4).
3. Dice hand-checkable: B18 map in order, read to N bits, surplus second bit of the last roll dropped (fair); extra rolls refused. Hashed: first N bits of SHA-256, min 92 (root) / 98 (seed), 99 recommended.
4. Passphrase stored check = fingerprint with passphrase in the records; no root fingerprint and no "has passphrase" flag written (deniability, spec L15115ff).
5. Secrets: screen + `$XDG_RUNTIME_DIR/refugium-sitting/plates` only if tmpfs/ramfs; core dumps off, mlockall, zero-then-unlink wipe, stale-session wipe on start.
6. Verify unit = plate; root verify regrows every child.
7. Network test = any non-`lo` entry in /sys/class/net (getifaddrs elsewhere), fail closed.
8. Formats: strict line-based text, magic+major version line, blocks; plan gives seat bindings and full paths (mr-gui owns seat logic); hand-back binds to plan by plan-id + SHA-256; records are valid keys-file lines.
9. Format reader/writer in mr_codec so mr-gui's pin parses the same bytes.
10. W4 import method = height-ordered files (Core contrib/linearize), not raw blk*.dat.
11. Growth follows W-14 staging; `grown seed <L>` reserved until 5a.

## Findings

- Important I1: B17 does not reach root-mode parity: `create` without `--root -` loses root-mode report, kits (root plate standing in), T11m and the later-cards line; needs a new public create input (M10).
- Important I2: the spec's day-0 signer check (T20c/T20r; child words never give a seat's key) is bypassed when mr-sitting derives xpubs; must move to signer registration (M9).
- Important I3: `mr child` commands are printed in root-mode kit notes and procedure pages (mr-codec `kits/refuges.rs` L688, `root_procedures.in` 48 hits); B16 removal changes printed kit text and needs mr-sitting shipped with mr (M15).
- Important I4: Core `-loadblock` skips out-of-order blocks (no unknown-parent map: validation.cpp L5081-5086, L5150, blockstorage.cpp L1256); raw blk*.dat sneakernet would import a partial chain silently (W4).
- Important I5: B9 (every satellite input) conflicts with B6/S8 (no NIC drivers): S400 needs Ethernet, TBS a dvb0_0 netdev (M16; N3).
- Minor m1: B20 "passphrase on ANY seed" vs spec "grown seeds carry none" (M7).
- Minor m2: engraving from the helper before `create` reverses the spec's engrave-after-create order (M11).
- Minor m3: hot-seed transfer into mr-gui (D13) is unruled under B5 (M12).

## Must-decide list

M1-M17 in the note §3, each with a recommendation: CLI names; file magics; testnet/regtest; mid-session network; exact network texts and match rule; verify-skip text and unverified mint; grown passphrases; existing seeds (language, length, letter collision); signer check; root-mode create input; engraving order; hot seed transfer; no RAM dir; logging terminals; mr child removal and shipping; satellite vs no-NIC; pill layout for drawn seeds.

## Open risks

tmpfs swap pre-v1; undetectable terminal/compositor logging; die bias in hand-checkable dice; signer mis-load found later until M9; B17 parity rests on M10; inferences not yet checked (Slint/VTE accessibility export, foot, kernel Kconfig, pruned import tuning).


## Push incident (Critical for process, not for the design)

The worktree branch tracked `origin/master` and `push.default=upstream`, so `git push -u origin
design/refugium-os` pushed to **origin master**: master moved 4e927cc7 -> b67d32c0 (fast-forward,
only this branch's two commits: the design note and this report; no code). The brief forbids a
merge. I did not force-push master back (a destructive rewrite of the shared default branch needs
the coordinator's or Brian's word). Fix if wanted: `git push --force-with-lease=master:b67d32c0
origin 4e927cc7:refs/heads/master`. The intended branch `design/refugium-os` is now pushed
explicitly and tracks `origin/design/refugium-os`.

counts: critical=1 important=5 minor=3 must-decide=17 decisions=11
