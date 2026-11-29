# Whole-diff review r1: the spec PR 39 build (no bare 0/1, cheapest added lock, export/for-spend network)

Worktree `refugium-pr3435`, branch `pr39-build`. Diff reviewed: `git diff 5913ada42~1 HEAD`
(RED `5913ada42`, GREEN `92bd9070f`; base `653ea6352` = spec PR 39 merged into `ae91c65ca`).
Spec: `design/SPEC_refugium_mr1.md` at the base (unchanged by the build). Toolkit manual commit
`3b1e49b` (`docs/manual/src/40-cli-reference/45-mr.md`). Read-only except this file. Probes ran
in a throwaway copy under `/home/claude/refugium-build/` (deleted after use). Nothing was mutated in
the worktree.

## Verdict: GREEN (0 Critical / 0 Important / 6 Minor / 6 Nit)

## What I checked, and how

1. **Constants printed sugared (Build impact (1), spec L6543-6578).** `tree.rs` `Renderer::go`
   and `wrapper_form` match rust-miniscript's `fragment_name` in the vendored
   `miniscript/src/miniscript/display.rs:240-280` exactly, including the order: `t` (`AndV(_,1)`),
   then `u` (`OrI(_,0)`) before `l` (`OrI(0,_)`), `and_n` for `AndOr(_,_,0)`, a `Check` over a bare
   key that is not a wrapper, and joined letters. `tv:`, `sln:` and `u:0` come out as
   rust-miniscript prints them. Every text path goes through this renderer: unit texts,
   `template_text`, `render_plain` and `render_display` (member `script`), and `bip388_policy`
   (`render.rs:712-719`). Descriptors are rust-miniscript's own Display. A grep of `mr-cli/src` and
   `mr-codec/src` finds no text taken from md-codec's `render.rs` and no hand-written `or_i(0`,
   `,1)` or `,0)` in production code.
2. **The bare-constant warning (Build impact (2), L6570-6577).** `describe::bare_constant_warnings`
   runs on `create` and on `upgrade` (`create.rs:1489`; `upgrade` reaches it through
   `up.is_some()`). `tree::bare_constants` leaves out exactly the folded child of `t:`, `u:`, `l:`
   and `and_n`. The tests cover both the warning and the no-warning cases.
3. **The lowering against §5a L6418-6481, line by line.**
   - *Needs*: every arm of `lower::child_needs` matches the spec's u and d lists:
     - root `Wsh`/`Sh`/`Tr`/`TapTree` gets NONE;
     - the X of `or_d`, `or_c` or `andor` (and_n included) and every thresh child get BOTH;
     - an `or_b` child gets d only;
     - the Z of `or_d` and the Z of `andor` get the slot's needs;
     - the Y of `andor` and of `and_n` get u only;
     - an `or_i` child gets u, and d unless the `or_i` is `l:` or `u:`;
     - the Y of `and_v` gets u;
     - `and_b` passes d;
     - `a:` and `s:` pass both;
     - `j:` passes u;
     - `c:` and `n:` pass d;
     - `v:`, `d:`, the `or_c` Z and the `and_v` X get nothing.

     I also checked these needs against the harness's `py/lower.py` `child_needs`.
   - *Sites* are named on the checked form (`go` reads `site()` and every child's needs before any
     child is written). The `or_d` X site, the `and_n` site (four forms) and the `and_v` site (swap
     when B, ends in a `VERIFY`-able opcode and not u) match L6465-6478. `or_c` and the removal form
     `and_v(v:X,v:L)` are left unchanged.
   - `ends_verifiable`: pk/pkh/c: end in CHECKSIG, multi in CHECKMULTISIG, multi_a in NUMEQUAL,
     thresh in EQUAL and the hashes in EQUAL. and_v and s: recurse; every other fragment returns
     false. This is correct per opcode.
   - **Open question 2** (X's last opcode and base read on the written X or the checked X): the
     build reads them on the written X, as the harness `lower.py` does. I tried to construct a
     member that tells the two readings apart. That needs a site inside another site's X (or at
     its tail), and every row-reachable shape rules it out: units hold no split; a root unit with
     branches takes no added lock (spec L6172-6174); and a nested `and_n` in a needs-d+u X stays an
     `andor`. The one distinguishing case, the harness composite
     `and_v(v:@older(288),and_v(v:@older(144),…))`, needs two added locks on one unit, which a row
     cannot make. So there is no divergence on real members. It is recorded in FOLLOWUPS
     `mr-spec-pr39-build-defaults` (2) for the spec thread.
4. **The written form is used everywhere.** `Member::tree`/`script` are the written form. Every
   producer of scripts, addresses or descriptors reads them:
   - `render::render_member` → `renderable_tree(member)` → `member.tree()`, used by `address`,
     `member`, `export` and the kits;
   - `bip388_policy` (member `--as policy` and the Jade figures);
   - `cost::tree_costs(m.tree())`;
   - `describe` `script:` lines;
   - the corpus `script`.

   `checked_tree`/`checked_script` are read only by `row_check`, `corpus_m3`'s `checked_script` and
   tests. `shape_tree` (checked) is read only by the path, key-set and dropped-key analyses in
   `paths.rs` and `describe.rs`. Those depend only on leaf and lock node ids and semantics, which
   the lowering keeps (it moves nodes and keeps their ids), so they are equivalent on either form.
   No address is derived from the checked form. **No Critical here.**
5. **The written-form assertion, with no fallback.**
   - `apply_row` runs `check_written` (typed + sane at `TypingValues`, only when the checked form
     passes) and returns `WrittenFormInvalid`.
   - `build` keeps it per slot for recovery (`!strict`) and returns it for a writer.
   - `row_check` re-checks the written form at real epochs and maps any failure to
     `WrittenFormInvalid`.
   - `member`/`address` exit through `ev.member()` or `row_check`; recovery names it through
     `slot_refusal`.

   I found no path that substitutes the checked tree. A failing written form leaves the shape as
   `Err`, and `member()` returns it.
6. **Duplicate rows on written scripts.** `guard::duplicate_rows` reads `written_tree` for both the
   symbolic and the clamped comparison (L6414). Two checked forms that lower to one written script
   are refused, which `pr39_duplicate_row_judged_on_written_scripts` exercises with a collapsing
   lowering.
7. **Needs are read on the checked form.** See 3. The vector `pr39_lower_needs_read_on_checked_form`
   pins it.
8. **Card bytes.** No encode, decode, header, card or vendor file changed. The only golden-address
   change is `m15_offline` `q13-addwait`, a member with an added lock, as L6470 allows.
9. **The `--network` refusal (Build impact (5), L10826-10849).**
   - `export.rs:741` calls `check_tlv_handout` per card, right after `read_card` and before
     anything is printed or any seat is filled (`heir_check` before it only stats the path).
   - `member.rs:96` now runs it unconditionally, so `--for-spend` and plain `member` both get the
     same `Error::TlvHandoutNetworkNotGiven` (same text, exit 1) as `address`.
   - A card with explicit paths passes (`!card.header.path_convention`). No other verb gained the
     check, as L10842-10843 says.
   - The PR 35 vector's `--for-spend` leg was updated consistently.
10. **TRACE.**
    - 38 new rows. Each names exactly one `fn` in the tree (none missing, none duplicated) and each
      appears as `ok` in `logs/pr39-gate.txt`.
    - The per-phase and per-column deltas match the rows (M3 +3, M5 +21, M9 +2, M11 +6, M12 +2,
      M13a +3, M13b +1).
    - The Total row 99+455+85+405+202+204+396 = 1,846.
11. **Re-cut vectors.** I lowered by hand (against L6451-6478) `add_deadline_neg_j`,
    `addwait_andor_pair`, `addwait_vc` (both rows, including the swap under `v:`),
    `addwait_n1_tap` (tr), `addwait_or_i_in_or_d_x`, `addwait_d_non_e_thresh`, `bare_thresh_older`,
    `bare_thresh_keys` and `thresh_disjunction`. All agree. Re-running the harness's own `lower.py`
    over `pr39-harness/rust_written.tsv` gives 8,596 of 8,596 equal.
12. **Probes beyond the tests** (copy under `refugium-build`, deleted). Over the rows property's
    template set, I took every add-wait and add-deadline (height and time) on every unit, alone and
    with `off` on each other branch, wsh and tr. That gave 10,728 row-check-passing members, 9,939
    of them lowered. Results:
    - `render::render_member(..).address(..)` succeeded on all of them;
    - `cost::tree_costs` on the written form succeeded on all of them, never failing the
      `max_weight_to_satisfy` self-check;
    - the written form's largest path weight was never above the checked form's.
13. **Property test is not tautological.** `check_written` (test) parses checked and written
    independently with rust-miniscript. It compares the normalized, sorted lifted policy (the real
    spending paths), `script_size()` and `max_satisfaction_size()`, plus Coldcard's operator and
    wrapper grammar. `pr39_written_form_rows_property` does the same on `Member` trees built by the
    evaluator.
14. **Secrets.** No new Debug, error, snapshot or vector carries a seed, entropy, words, xpriv or
    passphrase. `WrittenFormInvalid`'s reason is a rust-miniscript type or sanity message over
    placeholder keys. The new tests use the public `m11_common` seeds and synthetic keys.
15. **Gates.**
    - `cargo clippy --locked --all-targets -- -D warnings`: I re-ran it, exit 0.
    - fmt, doc, vendor-freshness and signet selftest logs show EXIT 0.
    - Suite: 2,429 passed, 0 failed, 31 ignored.
16. **Manual `3b1e49b`.**
    - The `--network` refusal text is byte-identical to `Error::TlvHandoutNetworkNotGiven`.
    - The warning text matches `bare_constant_warnings`.
    - The sugar list, the unit-text example and the cheapest-form examples match what `mr` prints.

## Critical

None.

## Important

None.

## Minor

**M-1. Members whose checked form fails are lowered anyway. `export` scans them in a form no
release ever wrote.**
- Where: `eval.rs` `apply_row` (`let written = (self.lowering)(&tree, …)`, run whatever
  `check_written` concludes), `eval.rs` `check_written` (`return Ok(())` when the checked form
  fails), and `export.rs:2125-2135`.
- Spec L6421-6427: "A member whose checked form passes is then **written** …; A member whose
  checked form fails is refused as before".
- The build lowers every member, including one whose checked form fails the row check. `member`
  and `address` still refuse such a member (`row_check` first). But `export`'s scan skips only
  `slot_refusal` and invalid members (pre-existing), so it derives the written form of a
  row-check-failing member.
- Failure scenario: a card from an earlier release (the only way such a member exists, L6410-6412)
  has an add-wait member that now fails the row check. `export` emits a lowered script that was
  never funded, or, if the lowering is untyped there, prints `skipped: member (e, s): <miniscript
  error>` where the old build printed the funded descriptor. Funds at the old checked-form address
  are then not scanned.
- Fix: keep `written = None` when the checked form fails typing or sanity, so such a member keeps
  its checked script. This changes no row-check-passing member.

**M-2. `policy_warnings` gives the internal error an "owner policy" suffix that contradicts it.**
- Where: `guard.rs` `policy_warnings` (the `SUFFIX` on every `slot_refusal`).
- Spec L6440-6444: "A failure is an implementation error, never a refusal of the row at `create`".
- With `WrittenFormInvalid` recovery prints: "slot 3: internal error in mr: … this is not a
  refusal of the row: please report it: owner policy, which `create` refuses; recovery derives
  every other member and names this one". The second half says the opposite of the first.
  `describe::op_mark` likewise turns it into a `RowCheck` mark in `mr units`.
- This can only happen with an implementation error, but the text is then misleading.
- Fix: special-case `WrittenFormInvalid` in both places.

**M-3. Ten TRACE rows cite a line off by one.**
- Where: `design/TRACE_mr_v0_1.md`, the "Spec PR 39 build log" table. The log claims "Lines below
  are the spec's at `653ea63`, grep-verified".
- Rows and their actual lines:
  - `pr39_vec_and_n_root`: L6496, actual 6495
  - `pr39_vec_and_n_thresh_child`: L6497, actual 6496
  - `pr39_vec_and_n_or_b`: L6498, actual 6497
  - `pr39_vec_or_d_x_in_or_d_x`: L6499, actual 6498
  - `pr39_vec_e36_pair_off_z`: L6502, actual 6501
  - `pr39_lower_needs_read_on_checked_form`: L6432, actual 6433
  - `pr39_written_form_rows_property`: L6437, actual 6439
  - `pr39_units_text_sugared`: L6563, actual 6559
  - `pr39_export_tlv_no_network_refused`: L10847, actual 10848
  - `pr39_member_for_spend_tlv_no_network_refused` and `pr39_member_tlv_no_network_refused`:
    L10848, actual 10849
- The quotes themselves are right. Fix the line numbers.

**M-4. The md-codec companion FOLLOWUP is not filed.**
- Where: `design/FOLLOWUPS.md` `mr-spec-pr39-md-decode-bare-constants` ("Companion: … entry to be
  filed"). There is no entry in `/home/claude/descriptor-mnemonic/design/FOLLOWUPS.md`.
- Spec L3849-3851 says "a cross-repo follow-up for descriptor-mnemonic, to be filed there with a
  companion". CLAUDE.md's cross-repo convention requires both entries, citing each other.
- Fix: file the md-side entry and cross-cite it.

**M-5. The M15 signet re-derivation and re-registration in Build impact (3) is deferred.**
- Where: Build impact (3), spec L3844-3846 ("the M15 signet members re-derived and
  re-registered"), and L6486-6490.
- The build re-pins the offline golden and tracks the hardware re-registration in FOLLOWUPS
  `mr-spec-pr39-build-defaults` for Brian. That is reasonable, since the cloud cannot reach the
  devices. But `scripts/signet-rehearsal/selftest.sh:52-55,616-705` stubs still model the old
  `tv:older(3)` and `and_v(v:older(3),1)` output, and the `run.sh:297-303` comment describes the
  old policy text.
- The run still works: `sugared_desc` swaps keys by regex and is form-agnostic. Do not close the
  item until the rehearsal re-registers.

**M-6. The gate run is not the CLAUDE.md gate as written.**
- Where: `logs/pr39-gate.txt`.
- That log is `cargo test` output. CLAUDE.md and plan §6 ask for `cargo nextest run --locked` and
  the TRACE rows "run by exact name (`-E 'test(=<row>)'`), with the matched count quoted". The
  phase-close commit quotes 38/38 from the full run instead.
- I confirmed all 38 rows pass in that log, and clippy passes on re-run. So this is a process
  deviation, not a hidden failure.

## Nit

- **N-1.** FOLLOWUPS `mr-spec-pr39-build-defaults` (2) says "X's last opcode (the or_d-X site's
  test …)". The test belongs to the `and_n` and `and_v` sites; the `or_d` X site never reads X's
  last opcode.
- **N-2.** `lower.rs` module doc: "no member a row can make has a site in the X of another site …
  (a root unit with branches takes no added lock, and a branch holds no split)". This is true. But
  the spec's own vector at L6501-6505 is phrased as a root add-wait on `wsh(or_d(pk(@0),pk(@1)))`,
  which the build correctly pins only at the lowering level (`pr39_vec_nested_checked_needs`). It
  is worth asking the spec thread to say that this vector is lowering-only.
- **N-3.** `bare_constant_warnings` names a constant outside every branch "the root, outside every
  unit". A template with locks outside its branches does have a root unit (`RootLocks`), so the
  wording is odd, and the manual's `create` paragraph does not mention this variant.
- **N-4.** `Evaluator::member` renders the checked form (`to_md1` + `render_plain`) on every call
  for a lowered slot, though only `row_check` and the corpus read it. That is extra work in the
  epoch sweeps. A lazy `checked_tree` would avoid it.
- **N-5.** The test helper `coldcard_text` returns `Ok` for any text that is not `wsh(`,
  `sh(wsh(` or `tr(`, including `sh(<miniscript>)`. That is harmless for today's presets, but it
  is a silent pass.
- **N-6.** There is no negative vector that `export` or `member` on an explicit-path card with no
  `--network` is *not* refused. The spec lists that vector only for `address` (L10848-10850). The
  code path is shared (`check_tlv_handout`'s `path_convention` test).

## Notes on the open question the build flagged

Open question 2 (X's last opcode and base read on the written X or the checked X) does not change
any member a row can make. In every row-reachable member, a site's X is a single unit and holds no
other site. The only distinguishing shapes need two added locks on one unit (the harness
composites), which a row cannot make. The build's written-X reading agrees with the spec reviews'
harness on all 8,596 corpus members. A spec sentence fixing the reading would remove the ambiguity
for other implementations, but nothing here blocks.
