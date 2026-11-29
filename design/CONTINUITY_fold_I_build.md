# Fold I build — RESUME here

> Kept current by the build controller after every phase. Written so the
> build survives a usage-limit interruption (owner, 2026-10-08 04:07 UTC:
> "Work in a way that you can lose nothing and recover smoothly when a usage
> reset happens 3-4 days from now"). Everything below is also in git; this
> file only says where.

## Where things are

- Worktree `/scratch/code/shibboleth/mnemonic-refugium-foldI`, branch
  `claude/fold-i-build` from `origin/master` `11b3cdde` (spec PR 74). Every
  commit is pushed. No PR yet (drafts are opened at the end, item 6 below).
- Plan: `design/IMPLEMENTATION_PLAN_mr_fold_I.md`, **GREEN** (R0 r1–r6,
  reports `design/agent-reports/R0-mr-fold-I-r*.md`). B6 source material:
  `design/agent-reports/fold-I-B6-trace-rows.md`, `fold-I-B6-journeys.md`.
- Deferred Minors/Nits: FOLLOWUPS `mr-fold-i-deferred-minors`; per-item
  status: FOLLOWUPS `mr-fold-i-root-mode`.

## Current state (update at every checkpoint)

- **Phase:** BUILT. Draft PR https://github.com/bg002h/mnemonic-refugium/pull/75
  (assignee/reviewer bg002h). CI all green at `8741ac13` (linux, windows,
  regtest Core 31.1, clippy, fmt, doc, trace, vendor; macos skipped by the
  workflow). The `cargo doc -D warnings` job is NOT in the per-phase gate
  list: run it locally with CI's flags before pushing doc-comment changes.
- **Done:** FI-12 toolkit manual: draft PR
  https://github.com/bg002h/mnemonic-toolkit/pull/99 (branch
  `claude/fold-i-manual`, 33d14e14 + f684124f); its CI passes (manual,
  lint, tests; one `build` job was pending at report time). Both PRs are
  drafts, assigned to bg002h; merge order: refugium #75 first, then
  toolkit #99. Final report sent to the owner.
- **WR2-M2 (owner 2026-10-08 13:48 UTC "Per shape"):** built test-first
  (`5239a035` RED, `114172b6` fix, `67c4e40f` docs); re-review 0C/0I
  (`whole-diff-mr-fold-I-final-r3-wr2m2.md`, 2 test-gap Minors filed); PR 75
  CI green at `67c4e40f`; the manual has no text on the rule (no change).
- **Last good commit:** refugium `8741ac13` (+ this file); toolkit `f684124f`.
- **Exact next action if resuming:** nothing owed by the build. Owner
  actions: review/merge #75 then #99 (not merged by Claude); re-make the
  M15 signet cards with the new build (plan §8); answer the open
  questions (Flags list).
- **WR2-M2 resolved** (owner 2026-10-08 13:48 UTC, "Per shape"): the
  heir-holds-every-seat rule runs per shape; refugium `114172b6`, manual follows.
- **Checkpoint rule (owner, 04:07 UTC):** commit + push at every RED, every
  GREEN and at least every ~20 minutes of work in progress (`wip:` if red);
  update this file at each checkpoint. One implementer at a time; read the
  plan's phase section, not the whole spec.
- **Models (owner, 04:08 UTC, "Sonnet"):** implementer agents for FI-5
  through FI-10 run on Sonnet (Agent `model: "sonnet"`); FI-4 finishes on
  Opus; the final whole-diff review stays on Opus. Never Fable.

## Phase status

| Phase | State | Commits |
|---|---|---|
| FI-1 layout, identity, room 16 | GREEN | 5fd05216, e5091d35 RED, d972077d GREEN, 33557338 clippy |
| FI-2 chain, mask, sources, fixtures | GREEN | 0a3aa3f8 RED, 2713f991 GREEN |
| FI-3 `mr root`, `mr child` | GREEN | e77144d9 RED, 7bef1ca8 GREEN |
| FI-4 shapes in verbs, verify per shape, display id | GREEN (weaker-shape row deferred, owner 05:00) | 897fb866 RED, wip 15ef7c6b … 168c02a5, 26a67a73, ce19f7cd, 4e22c4a6, 6bf7c39f GREEN |
| FI-5 seating, per-shape stubs | GREEN | 437d6500 mechanical, 896cba9d RED, fbd47a89 GREEN |
| FI-6 `create --root` | GREEN | 8a08d44c RED, e0cfe475 wip, 002ed11e GREEN |
| FI-7 kits | GREEN | 4503aef9 RED, wip 24605247, 091ab463, GREEN bc007d57 |
| FI-8 closing checklist | GREEN | 85b9cd50 RED, wip 0fcf797e, GREEN 844a1d1a |
| FI-9 ms-cli lines | GREEN | 9bdfc44c RED, wip, GREEN (see git log) |
| FI-10 pointer, procedures, (12a), (11), (8) | GREEN | ceafa85a (12a), 279fd69b spec block, 78e4edaa RED, GREEN (see git log) |
| FI-11 docs, item (13), final whole-diff review | done | see git log `fi11` |
| FI-12 toolkit manual 45-mr.md (own branch) | DONE | toolkit PR 99: 33d14e14, f684124f |

**How to tell where a phase stopped:** `git log --oneline origin/claude/fold-i-build`.
`fiN RED` without `fiN GREEN` → the RED rows are committed; dispatch the
GREEN half (the brief below, saying "RED is committed at <hash>; do GREEN").
A dirty worktree after an interruption → inspect `git status`/`git diff`;
keep it only if it builds, else `git stash push -u -m fold-i-wip-<date>`
(never bare `git stash`) and restart the phase half from its last commit.

## How each phase runs (owner rulings)

- One implementer agent per phase, TDD: RED commit (rows + stubs + TRACE
  rows), GREEN commit, gate, push. **No per-phase review** (owner
  2026-10-08 01:41 UTC); ONE whole-diff adversarial review (two lenses,
  spec fidelity + buildability) after FI-10, to 0C/0I, Minors/Nits to
  FOLLOWUPS (FI-11 step 6).
- Send the coordinator a line at each phase GREEN; stop at once on any
  Critical/Important, any CI-file edit or delete, or any printed text /
  behaviour beyond the plan.
- Gate per phase: `cargo nextest run --locked`; `cargo test --locked --doc`;
  fmt + clippy under the **pinned** toolchain (`/usr/bin/cargo` bypasses
  rust-toolchain.toml): `PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$PATH CARGO_TARGET_DIR=target-185 cargo clippy --locked --all-targets -- -D warnings`
  and `cargo fmt --check`; `bash ci/repro/vendor-freshness.sh`;
  `python3 scripts/trace-quote-check.py`; `python3 scripts/fold-i-identity.py --check`;
  the phase's rows by exact name vs the plan's count (plan §12).
- Owed to Brian's machine/CI (cannot run here): Core regtest rows at FI-1,
  FI-4 and FI-11 (`scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin`).

### Implementer brief template (fill N, HEAD, section, rows count)

> You are the implementer for phase FI-N of the mnemonic-refugium fold I
> build. Work ONLY in the git worktree
> /scratch/code/shibboleth/mnemonic-refugium-foldI (branch
> claude/fold-i-build, HEAD <hash>). Read CLAUDE.md first. YOUR SPEC:
> design/IMPLEMENTATION_PLAN_mr_fold_I.md §3 "FI-N …", with §1, §2, §3a's
> FI-N column, §6, §7 and Appendix A; normative spec
> design/SPEC_refugium_mr1.md (sections the plan cites); printed texts
> verbatim from the spec. PROCESS: RED commit (rows named exactly as the
> plan lists + stubs; run by exact name; confirm they fail except planned
> guards; TRACE rows with spec-verbatim quotes) → GREEN commit (re-quotes
> with their allowlist drops in the same commit) → gate (as above, each run
> once, output to ../fiN-logs/; re-run the full gate after any later edit)
> → push after each commit. HARD RULES: never --release; target dirs in the
> worktree; never `git add -A`; no CI-file edits, no deletes (STOP and
> report); no real secrets; hot.rs and exit_codes.rs byte-unchanged; STOP at
> a clean pushed commit and report any text the spec does not word (verbatim)
> or any change beyond plan/spec; never weaken a test; if context runs low,
> stop at a clean pushed commit and report what remains. FINAL: ≤12 lines.

## Owner rulings made during the build (all recorded in the plan)

O2 "Clean them" (23:31 UTC; procedures in spec §5c and `mr --help`);
verify warns per shape (23:34); O5 "Check every seat" (23:56; sibling.rs,
history.rs over every card seat; item (13) unchanged = hot.rs,
exit_codes.rs); display id "Every card" (00:11); O3 (this PR carries the
13 procedure sections); fold r4/r5/r6 decisions (00:36, 00:52, 01:21); no
per-phase review (01:41); checkpoint every ~20 min (04:07); Sonnet
implementers from FI-5 (04:08).

## Flags sent to Brian, awaiting his word (do not block)

**Ruled 2026-10-08 09:17 UTC ("Wait for spec"):** the refusal of a root
mask letter on a seat no role lists is NOT built this build (FOLLOWUPS
`mr-root-mask-letter-on-no-role-text`, owed-to-spec). **Still open:** the
procedure-cleaning card (A/B/C) for FI-10 step 2's 62 unsettled sites.

Invented wordings (the spec gives none):
1. "coins: flip <n> is not H or T (or 1 or 0)" (FI-2)
2. "dice: roll <n> is not a digit 1 to 6" (FI-2)
3. "root <n>: <reason>" for a mistyped ms1 root (FI-2)
4. T7: "root <n>'s passphrase and its repeat differ", exit 1 (FI-3)
5. the new verbs' help lines: "Make a root from coin flips, dice rolls or
   pill draws, on the offline computer." / "Re-find a root's children, on
   the offline computer." (FI-3)
6. FI-4: the `--shapes` file's errors (9 texts, in the `fi4 wip` commits'
   source: `--shapes`: the file holds no block / at most 8 shapes / not a
   block key / given twice / takes a whole number / own-wallet slot list /
   one template or preset / give its slot table / cannot read the file);
   T14's listing line "shape {k} (id {x}): seats @0, @1"; "shape {k}: "
   prefixes on `verify`'s own-wallet line and `create`'s per-shape cost
   lines (K ≥ 2).
7. (ruled 05:00 UTC "Drop it for now": weaker-shape line not built.)
8. FI-4 finisher: upgrade "`--room` needs the path convention: this md1
   card's origin paths are not the Refugium path convention, so `upgrade`
   cannot reserve room for later shapes on it"; units "`--shape` picks a
   shape of an mr1 card: a template or an md1 card has no shapes, so give
   an mr1 card or leave `--shape` out".
9. FI-5: K ≥ 2 stub-mismatch text lists the expected stubs joined by " or ".
10. FI-6 placeholder renderings the spec leaves open (all in FOLLOWUPS
    `mr-fold-i-root-mode` (6), owed a spec wording): T5's `<card id | key
    record>` ("key record"; a given card as `set <id>`); T6's seat when a
    letter sits on several seats (the last); the letter-A line's `<n>` (the
    ordinal among the card's letter-A seats not made by a root); the report's
    `<delay>` ("52560 blocks"; "height N", "time N", seconds x512) and `<path>`
    ("heir path" when every key's letter is an heir's, else "path of @a +
    @b"), shapes grouped ("shapes 0, 1 and 2"); T20r's "seat(s)" and
    "children" printed as written; several failing seats = one T20c line
    each, each ending with the tail; T11m names the first unused letter.
    Not built (no wording): the report's "per shape, which seats each root
    makes"; a mask letter on a seat no role lists is not refused (the spec
    says refused, no text); the kit prints "kit <name>: label the plate
    \"seed A (your own seed, not a root)\"" and "kit <name>: two letter-A
    plates in this kit: only the hot child's goes on a hot device".
11. FI-6 deviation from the plan's row text: `fi_create_root_t20c_fact_line_
    byte_identical_three_causes` is ONE input (the keys of the swapped map
    `B,C,E,G,F,H,D` given with `B,C,E,D,F,H,G`), which a map typo and two
    signers loaded crosswise both give; two swapped `--keys` arguments cannot
    reach T20c (a key at another seat's path is refused first, by the path
    check). Extra test code inside existing rows only (T5 over a given card).
12. FI-7 invented wordings (the spec words none; all in `kits.rs` / `error.rs`
    / `plates.rs`), verbatim:
    - kit summary: `  root plates: root 1 (kept apart from the card and from these
      notes)` (several: `root 1, root 2`); the creator's `ms1 plates:` lists
      only seeds no root made (`none` when there are none).
    - root plate label print: `kit alice: label root 1's plate "<label>"` (the
      default label, or the plain label under `--root-label-set-id`).
    - index line, per letter, joined by ", ": `root 1 made letters B (BIP-85
      BIP-39 application, English, 24 words, index 270074, from the root's
      words and root 1's passphrase, typed from memory, none if it has none; it
      is written in no kit), D (…)`.
    - offline-guessing note's labelled-plate clause sits before the pointer:
      `…every plate and every kit; this run put the set id on root 1's label:
      the labelled plate is not deniable either; <pointer>`.
    - the history-off line is the notes' third line (after the set id and the
      digest), so it precedes every `mr child` line; the wipe, destroy, J11
      (one line over all roots, WB6-M5), later-card lines follow the layout and
      offline-guessing notes; the one-root print only with one root all of
      whose letters the creator lists (the report's condition).
    - re-mint sheet of a shapes or root card: first line, the note (no
      template, axis, slots or own-wallet items on a `--shapes` run; `the shapes
      file (`--shapes FILE`, printed below in full)`; `--room N` when not 16, on
      every card), then `the shapes file, in full, every block verbatim (give it
      to `create` as `--shapes FILE`):` and the file's lines indented two spaces
      (blank lines empty), then `seat @<i> (letter <L>): <source>` per seat
      (`the hot child's own key` for the hot seat; `ms1 plate <L>`; `mk1 plate`;
      in other kits a root child's seat `mk1 plate of seat @<j>, in this bag`
      or `, in this kit`), then, in the creator's kit of a `--root` card, the
      mismatch line and `` `--root` is never given to a re-mint ``.
    - the mint line of a hot child's ms1 plate: `…: to mint it, run `ms encode
      --phrase -`, type the hot child's words (child 24/0 of seed B, letter C)
      on its standard input and end with Ctrl-D on a line of its own (end of
      input, not an empty line; they are printed on stderr with the hot-child
      line, not here)`.
    - K ≥ 2 stub line (`create` and `decode`): `(0, 0) stub: <s0> (shape 0's),
      <s1> (shape 1's), …; each `mk encode` line carries the `--policy-id-stub`
      of every shape that uses its seat`; K = 1 unchanged.
    - bag step, root run: `minted again from your seeds (B: <key-source gloss>;
      D: <gloss>; C: the ms1 plate of C)`; on K ≥ 2 with differing stubs one
      `` `mk encode --xpub XPUB --origin-fingerprint FP --origin-path "PATH"
      <stub flags>` for seat @<i> `` per seat.
    - extras in a root run: a seat of a seed no root made keeps `…, seed C,
      sc:…: keep away from seed C`; per-seed lines `seed B: @0's at the
      extras' place`.
    - the creator's kit of a root run with a root-made hot parent she lists:
      `kit alice: no ms1 plate for hot seat @2: root 1's plate restores it
      (seed B is its child)`.
    - Behaviour: a creator whose seeds are all root-made holds no ms1 plate, so
      her kit has no `PASSPHRASE_TEST_NOTE` (the offline-guessing note stands
      in); the kit note `seed B's plate alone spends the hot path…` still names
      a seed-B plate she does not hold (open; wording owed).
    - Not built (owner-pending): the refusal of a root mask letter on a seat no
      role lists (carried item (c); the controller sends its text).
    - `root_fixtures::write_shapes_file` now writes beside the file and renames
      (parallel rows raced on one path).
13. FI-8 invented wordings and placements (spec silent; all in `error.rs` /
    `guard.rs` / `rootrun.rs` / `create.rs`), verbatim:
    - the words prefix is a checklist line of its own, printed before T20,
      before each extras line and before each heir plate check (the spec says
      "printed before every closing-checklist line that types words").
    - T20's command keeps the placeholder style of §6's other printed
      commands (a `<…>` is a shell redirection): `` `mr verify MR1_CARD
      --network <net> --set-id <id> --seeds "SEEDS_YOU_HOLD" --keys "KEY_1"
      "KEY_2"` `` followed by the gloss `, MR1_CARD being this card's strings,
      SEEDS_YOU_HOLD every word set `mr child` printed for this card, and
      every other seed your role lists that has no passphrase of its own: its
      ms1 plate or its words, and KEY_1, KEY_2 and so on those fresh records
      and plates, one quoted value each (a seed with its own passphrase is
      given by its seat's record in `--keys`)` then the spec's `: it passes
      when it exits 0 and prints, …`; `<k>`, `<i>`, `<fp>`, `<path>` stay as
      the spec writes them in the prose.
    - heir plate check: `` before sealing bob's bag: `mr verify MR1_CARD
      --network main --set-id <id> --seeds "BOB_PLATE" --keys
      "BOB_BAG_MK1_PLATES"` `` (the spec's `<NAME>_PLATE` and `<that bag's mk1
      plates>` as upper-case names); the re-run branch is the next line.
    - order: opening, words prefix, T20, the other §6 lines (each extras line
      after its prefix), the heir plate checks, T8 per root, then consent /
      Jade / Coldcard / migrate / hot checks / seat-check step / signer-screen
      lines / destroy line. T8 sits in the checklist (spec Build impact (9))
      and in the kit notes (FI-7).
    - the signer-screen line is the per-shape form in every run, K = 1
      included: `` before the first deposit to shape 0 (id X), register shape
      0's policy on a signer and check its first `mr address --shape 0` on the
      screen ``.
    - the plan's `j8` (J3's card, root FX2) is refused by `create` (FX2's mask
      lists G, Carol's seat takes K); `fi8_checklist.rs` has its own `j8`
      (J1's roles and root FX1, Carol heir of her own seed K at seat @2).
    - `fi_checklist_t20_heir_word_set_omitted_exit_1` reads "Omitting an
      heir's word set gives exit 1" as: the heir's seat is filled by his word
      set alone (only the creator's own record in `--keys`); with records for
      both seats and his seed left out `verify` exits 0 ("seat @1 is only
      filled"). Spec L20921 may want a sentence.
Also: a `0x02` ms1 root refused even in English (FI-2, per B6's row); `mr
child` given a root as an argument reuses a usage text saying "seeds go in
--seeds", which misreads for `mr child` (FI-3).

## How to verify the state

`git log --oneline origin/claude/fold-i-build`; then the gate commands in
"How each phase runs" (full suite last measured: 3553 pass at FI-3 GREEN);
plus the finished phases' rows by exact name (plan §12 counts).

## Notes for the final whole-diff review

- FI-4 deviations: J4's 2nd shape is `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))`
  (the plan's `multi(1,@0,@2)` fails rule 3); J4's hot letter comes from
  seeds until FI-6's `hot` token; the sort row uses `wsh(sortedmulti(…))`;
  no codec file `fi4_guard.rs` (all 23 rows CLI). Measured lengths: J1 1
  string/70 chars; J4 2 chunks/168; J3 4 chunks/315 (spec "about 5" → 4;
  `mr-shape-lengths-measured` owed-to-spec).

- FI-3: a root given as an argument to `mr child` reuses a usage text
  saying "seeds go in --seeds" (misreads for `mr child`).
- FI-1 judgement calls (in its GREEN message): `m13b_upgrade_create_parity`
  compares all but the room; two m7 vectors re-laid to keep the spec's
  conditions; four SeatingCard fixtures refresh `.seats`.

## End of build (after FI-11)

Push; open draft PRs (this repo; toolkit `claude/fold-i-manual` for
45-mr.md), PR body names the m4 header rows the flag regrouping breaks and
the three item-(13) deviations; report links, CI state and review counts to
the coordinator; do not merge. List the signet cards to re-make (plan §8):
m15-dfa943, m15-cb3a77, m15-c44813, m15-d9b678, m15-b2ee03.
