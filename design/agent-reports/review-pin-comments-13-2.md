# Review: miniscript pin-comment PRs after 13.2.0 (brief review-pin-comments-13-2)

Reviewer: Sonnet 5.5 (class D slice). Author of the PRs: Sonnet (report.md in this directory). First review of
these heads, so there is no previous fix commit: 0 of the findings below come from a fix round.
Heads reviewed: mr #141 d31cc7e1, refugium-wallet #63 4f19b070, mnemonic-gui #42 26b4f63b (all draft, one commit each).

## Verdict on the question
All three PRs state the 2026-11-03 decision correctly. No false fact is left in any touched Cargo.toml comment or in
the FOLLOWUPS entry; the gaps are omissions (below). No Critical, no Important.

## Facts checked against the real thing (my commands, 2026-11-03)
- Decision sentence: the three Cargo.toml blocks, joined and whitespace-normalised, equal the ruling's sentence
  (architect report line 20) exactly (string compare run for mr, rw, gui: all MATCH). It also equals the landed toolkit
  (12e013bc) and md (b94f3336) sentence.
- Diffs: `git diff origin/HEAD...HEAD -U0` for each repo; every changed Cargo.toml line starts with `#` (0 non-comment
  changed lines in all three); mr also +7 in design/FOLLOWUPS.md. Rev ff4732e5 unchanged.
- rust-miniscript (fork clone, `git tag --contains`): of #910 (78254b2), #915 (ddc42c7), #911 (b2f21d2), #929 (7cd03d0)
  none is in tag miniscript-13.2.0; #1039 (319e3c7, "13.x: descriptor: fix taproot tree formatting") is, and it is the
  backport of #953 (ff4732e). 13.2.0 `src/descriptor/mod.rs` has 0 `pub fn derive_at_index|into_definite`.
- gui relabel: #910 = "Add support for sortedmulti_a"; #915 = "remove SortedMultiVec and use Terminal::SortedMulti";
  `derive_at_index` and `into_definite` are added by commit 1062144, inside the #911 merge (b2f21d2^1..b2f21d2^2).
  The old gui label ("PR #915 SortedMultiA in Terminal") was wrong; the new one is right.
- mr FOLLOWUPS facts: `cost.rs:241` is `fn witness_script_wu` (grep), `:265` is `fn scriptsig_extra_wu`, `:478`
  `thresh_backstop`, `:201` `self_check` on the thresh-free branch. #1046 (merge 20596a5, 2026-10-03), read at
  upstream/master `src/plan.rs:235-262`: `satisfaction_weight = witness_size + scriptsig_size*4`; `witness_size` adds
  `varint(script_len)+script_len` for Wsh/ShWsh; `scriptsig_size` gains one byte for ShWpkh (1+1+1+1+20) and ShWsh
  (1+1+1+1+32). The pin ff4732e `plan.rs` has neither. So "a #1046 miniscript makes mr count the script twice" is true.
- Branch `triage/e10-thresh-backstop` exists (worktree /scratch/code/shibboleth/mr-triage-e10); it is not on origin yet
  (`git ls-remote origin 'refs/heads/triage/*'` is empty).
- Landed toolkit tripwire (origin/master): `.github/workflows/miniscript-fork-tripwire.yml` + `ci/miniscript-tripwire.py`,
  BASELINE 13.2.0, NEXT STEPS name every repo carrying the pin. So "the tripwire watches for it" is true.
- Other stale text: `git grep 'through 13.1.0\|#953'` in the three trees (vendor, agent-reports excluded) finds no other
  Cargo.toml claim; mr `scripts/factcheck/Cargo.toml` has a `[patch]` but no comment.
- Gates re-run by me on the heads: mr `ci/code-docs-check.sh` exit 0; rw `ci/code-docs-check.sh` exit 0 (the author's
  report could not show this one); mr `scripts/trace-quote-check.py` exit 0. CI at review time: mr, rw, gui all still
  in progress (clippy/fmt/doc/vendor/manual-lint green on mr; clippy/msrv/snapshots green on gui).

## Author choices (as asked)
1. Replacing the stale "#953 ... in no release through 13.1.0" claim instead of appending: right. The old sentence was
   literally true of 13.1.0 but, left beside the new one, says the Display fix is a reason for the pin, which 13.2.0 (#1039)
   ended. Replacing is what toolkit and md did.
2. No tripwire path: see M1. The brief told the author to match the landed wording; both landed texts name the toolkit
   workflow, and the three repos have no tripwire of their own.
3. gui relabel #910/#915/#911: correct (verified above).

## Findings

(Critical and Important: none.)

### Minor

**M1. mr `design/FOLLOWUPS.md` +7 (head d31cc7e1, lines 6761-6766): the entry names one of the two compensations #1046
makes redundant, and has no Companion.** No sentence is false, but "mr would count it twice" is said only of the witness
script. `cost.rs:265` `scriptsig_extra_wu` (`ShWsh | ShWpkh => 4`) also makes up the missing push opcode byte, and #1046
fixes that too (pin `plan.rs` `scriptsig_size` has `1+1+1+20` / `1+1+1+32`; upstream master has `1+1+1+1+20` /
`1+1+1+1+32`). The architect's V6 and the toolkit's already-landed entry `miniscript-pin-moves-double-count-mr-cost`
(toolkit `design/FOLLOWUPS.md`, cites `:241, :265`) list both; that toolkit entry also says "No mr-side FOLLOWUPS line
was filed", so the two should cross-reference. Failure: the cycle that moves the pin reads only the mr entry, removes
`witness_script_wu`, and leaves the +4 WU arm; thresh-free `sh(wsh())`/`sh(wpkh())` are refused by `self_check`
(4 > 1 WU), but `sh(wsh(thresh(..)))` passes the 73 WU `thresh_backstop` and prints a figure 1 vB too high. Contained
by E10 and the "re-derive the compensations" step, so Minor; the fix is one clause. (The brief to the author gave the
entry's content without `:265`, so the gap is in the brief, not the author's reading.)
Fix text (replace the title, the `What` line, and add a `Companion` line after `Status`):

    ### `mr-cost-double-count-on-miniscript-move` — mr-codec makes up two planner under-counts that #1046 fixes; a miniscript carrying #1046 would count both twice

    - **What:** the planner at the pinned rev under-counts two things, and `mr-codec` adds both itself: (1) the witness script and its length prefix of a `wsh()` or `sh(wsh())` witness (`crates/mr-codec/src/cost.rs@5ed5b66f:241`, `witness_script_wu`); (2) the push opcode byte of the witness program in the scriptSig of `sh(wsh())` and `sh(wpkh())`, 4 WU (`cost.rs@5ed5b66f:265`, `scriptsig_extra_wu`). Upstream #1046 fixes both, so a miniscript that carries it would count both twice. The self-check refuses thresh-free shapes; whether thresh shapes are caught is under triage E10 (`triage/e10-thresh-backstop`).
    - **Companion:** toolkit `design/FOLLOWUPS.md::miniscript-pin-moves-double-count-mr-cost`

I applied this text to a scratch copy of the PR tree (git archive, own throwaway repo): `ci/code-docs-check.sh` exit 0
(458 files), `python3 scripts/trace-quote-check.py` exit 0 (0 new, 0 stale).

**M2. "the tripwire watches for it" has no referent in mr `Cargo.toml:64-66`, refugium-wallet `Cargo.toml:50-52`,
mnemonic-gui `Cargo.toml:134-136`.** None of the three repos has a miniscript tripwire (mr, rw and gui carry a workflow
set without one; the only hit for "tripwire" in the three `Cargo.toml` files is this new line). The one that exists is
toolkit's `.github/workflows/miniscript-fork-tripwire.yml` (now on toolkit master, BASELINE 13.2.0); the toolkit's landed
comment names it, and md's names "the toolkit's miniscript-fork-tripwire workflow". The brief told the author to match
the landed wording and layout; dropping the path leaves a reader of rw or gui with nothing to follow. True but
unfindable, hence Minor. Fix text, same parenthesis in all three (it does not name BASELINE, which moves):

    # when one release carries #910, #915, #911 and #929; the tripwire watches for
    # it (mnemonic-toolkit's .github/workflows/miniscript-fork-tripwire.yml).

with mr and rw continuing "See descriptor-mnemonic's Cargo.toml for the full rationale." (see M3), e.g. mr:

    # when one release carries #910, #915, #911 and #929; the tripwire watches for
    # it (mnemonic-toolkit's .github/workflows/miniscript-fork-tripwire.yml). See
    # descriptor-mnemonic's Cargo.toml for the full rationale.

**M3. refugium-wallet `Cargo.toml:47-52`: the replacement leaves the block with no reason for the pin and no pointer.**
The old last sentence gave the reason (#953); the new sentence lists #910, #915, #911, #929 as bare numbers, and rw's
text never says they are rust-miniscript PRs or what they add. mr kept "See descriptor-mnemonic's Cargo.toml for the
full rationale"; rw has no such line. Add the same sentence as in M2's rw text:

    # Kept by decision 2026-11-03 (architect miniscript-13-2): no 13.x port; drop
    # when one release carries #910, #915, #911 and #929; the tripwire watches for
    # it (mnemonic-toolkit's .github/workflows/miniscript-fork-tripwire.yml). See
    # descriptor-mnemonic's Cargo.toml for the full rationale.

Run: M2/M3 and the gui text below applied to scratch copies; each patched `Cargo.toml` parses (`python3 -I`, tomllib) to
a table equal to the PR head's, so the edit is comment-only; rw and mr `ci/code-docs-check.sh` exit 0 on the edited trees.
(`cargo metadata --locked` not re-run on the edited text: the parsed tables are identical, so the lock and manifest
graph are unchanged.)

### Nit

- **N1.** gui `Cargo.toml:129-130` after the relabel: the unrewrapped lines leave an orphan `# — crates.io 13.x lacks
  them and md-codec`. Reflow to `# — crates.io 13.x lacks them and md-codec fails to compile. A `[patch]` only` /
  `# applies at the ROOT of a build, so the` (then the existing "toolkit's own patch ..." line follows unchanged; tested
  as a comment-only edit in the scratch copy).
- **N2.** gui `Cargo.toml:126-129` says md-codec "needs" #910, #915, #911; the sentence added below says drop at
  #910, #915, #911 and #929. Both are right (md's own comment: #929 has no source marker, a drop attempt's build catches
  it), but a reader may ask where #929 came from. Optional: end the parenthesis with "(#929, generic `Descriptor::plan`,
  is the fourth the drop check needs)" or leave as is.
- **N3.** The FOLLOWUPS entry names `triage/e10-thresh-backstop`; that branch is local only (worktree
  /scratch/code/shibboleth/mr-triage-e10, uncommitted RED test) and not on origin as of this review. The name is as the
  brief fixed it. When E10 lands, add its report path (`design/agent-reports/triage-e10.md`) to the entry.
- **N4.** Not in these PRs: the toolkit entry `miniscript-pin-moves-double-count-mr-cost` says "fail-closed (a refusal,
  not a wrong figure)" and "No mr-side FOLLOWUPS line was filed". The first becomes false for thresh shapes if E10 is
  CONFIRMED; the second is false once #141 merges. Owner: the toolkit PR that next edits its FOLLOWUPS (T3 touches the
  same entries).

Previous round: none (first review of these heads). 0 of the findings come from a fix commit; the PRs were authored
by a Sonnet implementer (effort not recorded in its report).

Counts: 0/0/3/4
