# Refugium architecture and agent onboarding

Status: independently reviewed, 0 Critical / 0 Important, 2026-10-30.
Report: design/agent-reports/refugium-architecture-plan-review.md.
This is documentation of existing implementation,
not a wallet specification or a new feature. The operator explicitly expanded
the architecture task to mr, mr-gui and refugium-wallet.

## Scope and baselines

Two Git repositories own the three names: mnemonic-refugium contains mr-codec
and the mr CLI; refugium-wallet contains mr-gui, refugium-view and refugium-node.
Use isolated sibling worktrees on docs/refugium-architecture. Runtime baselines
are mnemonic-refugium a0866aa31d325bb44f01e886d624e9390211d852 (origin/master)
and refugium-wallet f081c7bea12c9328c118575b8fe0ecdfcf054997 (origin/main),
verified against the remote on 2026-10-30. Preserve the primary mr checkout's
design branch, unrelated files, other agents' branches and worktrees.

The GUI's locked mr-codec revision is an independent consumer snapshot, not
the mr repository's current source baseline. Record both. Likewise distinguish
active W-14 design/build work from merged code; no private working notes or
real wallet data are needed. Firmware and the rest of the constellation are
interfaces and reading routes only. No runtime/dependency changes, launches,
node writes, device operations, merges, tags or releases belong to this task.

## Deliverables and order

1. Source reconnaissance in independent contexts for mr and the GUI workspace;
   persist each report in its owning repository. Parent owns the guide.
2. Review this plan independently before authoring the guide. This explicit
   Codex onboarding assignment uses independent documentation review; it does
   not claim completion of Claude-specific product/release review gates.
3. In mnemonic-refugium, author docs/architecture/README.md (about 1,500–2,500
   words), SOURCE_MAP.md, WORKFLOW.md, OPEN_QUESTIONS.md and inventory.json.
   Explain the ownership graph, public/secret and online/offline boundaries,
   actual end-to-end flows, specification/build status, change ownership,
   consumer pins, representative tests, and how to refresh the map.
4. Add compact root AGENTS.md files to both repositories, with explicit loading
   of existing guidance, a local sibling route and an immutable guide fallback.
   Provide a reusable model-neutral onboarding prompt. Record that the wallet
   has no repository CLAUDE.md at the baseline; do not invent one. Keep the
   detailed process in WORKFLOW.md. Link from the existing repository READMEs.
5. Add a small Python standard-library checker for this two-repository snapshot.
   Keep its supported link grammar narrow: local inline links and recorded
   full-SHA GitHub blob/tree targets, no moving-branch links. Check Git objects,
   source ancestry, cached default refs, manifest/lock/config hashes, selected
   codec resolutions, target kinds and simple heading/line fragments. State
   exclusions. Use focused negative tests with synthetic repositories before
   implementing the checker; reuse lessons from the constellation validator.
6. Independently review the complete delivery against the source and onboarding
   journey. Persist reports verbatim in separate commits before any fold;
   resolve Critical/Important findings, rerun affected checks and re-review.
   Follow applicable Minor/Nit disposition policy rather than review thrashing.
7. After the guide is reviewed, update the existing constellation workspace
   template/navigation to include Refugium and install the matching root
   AGENTS.md. Keep the original constellation snapshot historically accurate.
   Sign commits, push documentation branches under existing authorization,
   verify remote parity and leave a delivery receipt with refresh/onboarding
   instructions. Do not merge or delete branches.

## Acceptance and coverage

A fresh agent can identify which repository/crate owns a change; distinguish
the CLI from mr-codec and the Slint mr-gui from the separate utility GUI; trace
card/descriptor, create/restore and node/transaction flows; find the source,
tests, normative documents and current follow-up records; and identify which
behaviors exist only in plans or newer/unmerged revisions.

Every strong architectural assertion has a source route. inventory.json records
exact revisions and dependency resolutions separately. Markdown targets and
snapshot hashes must pass the checker. Its regressions must reject broken
links, wrong kinds/fragments, mutable/unrecorded revisions, snapshot drift and
invalid metadata. Compact initialization files must work in sibling worktrees
and offer an immutable fallback for standalone clones, with retention/repinning
instructions for branch integration.

Run the documentation checks and relevant cheap existing static guards before
review. Build/CI commands are linked to their owning files, not represented as
executed runtime validation. This task does not run wallet workflows, full Rust
suites, network/Bitcoin Core integration, Nix release builds, screenshots,
hardware tests or secret-erasure experiments. Report these limits explicitly.
