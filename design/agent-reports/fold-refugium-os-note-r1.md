**⚠** Important items I-1, I-2 and I-4 are only partly applied, and I-5 is not applied. The open texts are under "Stopped" and "Partly applied" below; each needs a decision before the spec author relies on the note.

# Fold of review r1 into the refugium-os design note

Agent: Claude Haiku 5.5 (claude-haiku-5-5), agent type fold.
Review: design/agent-reports/review-refugium-os-note-r1.md (Opus 5.5, head 3c7ef6da, note at aca0452a).
Note: design/DESIGN_refugium_os.md. The note was byte-identical to aca0452a before the fold (`git diff --stat aca0452a HEAD` empty).
Fold commit: 45cf8cd1 (note and FOLLOWUPS only).

Method: every fix text was taken from the review file by script (the quoted segments of each "Fix text" line), not retyped, except the unquoted tokens the brief names (`hot-seat @<j>`, `hot-floor <none|0..15>`, `hot-taken <L,…>`, `label default`, the I2 sentence of I-2). Each edit asserted that its anchor occurs exactly once and that the new text does not yet occur (RED), then that the new text occurs once (GREEN). All 13 edits passed.

Rulings applied (Brian 2026-11-15): I-1 = I2 carries `hot-parent-passphrase yes|no`, so the main fix text and the §2.6 amendment are applied and the "If Brian's deniability rule must win" alternative is not. I-6 = the new `mr-sitting verify --plan <I1> --hand-back <I2>` subcommand, as the fix text states.

## APPLIED

- **I-1** (Important): §2.12 `hot` bullet replaced with the fix text. §2.6 sentence on I2's passphrase flag replaced with the amended text (single quotes as given). §2.11 I1 `hot` block: `hot-seat @<j>` inserted after `hot B 12`.
- **I-2** (Important): §2.4 "Hot child" row, Entropy cell replaced (`hot::hot_child_search` text). §2.11 I1 `hot` block: `hot-floor <none|0..15>` and `hot-taken <L,…>` inserted after `hot B 12`. §2.12 `hot` bullet: the I2 sentence appended.
- **I-3** (Important): §2.8 first bullet ("each root plate ...") replaced. §2.12 `root` bullet: the `letters none` sentence appended.
- **I-4** (Important): §2.4 Root row, Plate cell replaced; §2.13 I3 root block `label A` changed to `label default`.
- **I-6** (Important): §2.8, new bullet after the Override bullet, with the `verify` text. The "- " list marker is mine; the text is verbatim.
- **I-7** (Important): §2.14, new paragraph ("Exception to byte parity ...") after the parity-test paragraph. §4, new bullet for the `mr_codec::error` L357 erratum.
- **I-8** (Important): §2.5 refusals bullet, last item replaced with the published-input text.
- **N-2** (Nit): §2.3 `child` synopsis, `[MR1_CARD]` → `[MR1_CARD]...`.

## PARTLY APPLIED (open texts; not placed)

- **I-1**: the review asks for `hot-seat` to be added to the §2.11 `hot` description (L488-489 at aca0452a). No text is given for that description, so it is not applied. The §2.11 block now shows `hot-seat @<j>` with no description line.
- **I-2**:
  - The "§2.7 order" sentence is not applied. §2.7 has no order list; the session order is the §2.8 "Order of the session" bullet. Text: "the hot child is derived after every `existing` key's letter is read, with those letters in `taken`". Target section needed.
  - The parenthetical explanations in the fix text (mr-gui computes `hot-floor` from the history input given to `create`; `hot-taken` is every seat letter and lettered bundle entry) are not in the note. The two new §2.11 lines have no description yet.
- **I-4**:
  - Not applied: "The set-id plain label (`--root-label-set-id`) cannot be engraved in-session ... or dropped (Brian)". This contains an undecided product choice (offered after `create` as a separate label, or dropped) and the review gives §2.8 or §2.13 as the placement. Brian decides.
  - The Root cell as applied says "(spec L15173-15174, verbatim)" because the fix text says so. The spec text itself is not copied into the note. Confirm that is wanted.
  - §2.13 consumer sentence (the letter is engraved beside the ms1 plate) still applies to all plates; the fix text gives no replacement for it.

## STOPPED (not applied)

- **I-5** (Important): the anchor is "after 'equal exit codes over:'", which sits inside the parity list of §2.14 ("every source ... × networks {...}"). Inserting there splits the sentence. The fix text is ready (review I-5, quoted); placement is needed.
- **Rulings record** (Brian 2026-11-15, I-1 and I-6): the note does not record B35 or B36 anywhere (the header cites only B1-B34). No anchor exists for the one line the brief asks for, so nothing was added. Decide where the record lives and the wording.

## FILED (FOLLOWUPS, heading "Deferred minors: refugium-os note review r1 (owning phase `refugium-os-w1-spec`)")

No M item gave an exact replacement or insertion text, so all eleven are filed: `os-note-r1-m1` to `os-note-r1-m11`. Of the N items, N-2 was applied; `os-note-r1-n1`, `os-note-r1-n3`, `os-note-r1-n4` and `os-note-r1-n5` are filed. Each entry is one line with its problem, "Surfaced: design/agent-reports/review-refugium-os-note-r1.md M-<n>" (or N-<n>), and "Owning phase: `refugium-os-w1-spec`".

## Consistency gaps seen, not edited (no text given)

- §3 O3 still says "I2 carries no flag, for deniability", which the §2.6 amendment (I-1) now contradicts.
- §2.3 (invocation) does not list the new `mr-sitting verify` subcommand that I-6 adds to §2.8.
- The header "B1-B34" and "[O4]" values (N-1) are filed, not changed.

## Commits and push

- Fold commit 45cf8cd1 (design/DESIGN_refugium_os.md, design/FOLLOWUPS.md).
- Report commit: this file, committed on its own.
- Push: `git push origin HEAD:refs/heads/design/refugium-os` (explicit refspec only), 3c7ef6da..5cbfa308.
- Post-push check: `git ls-remote origin refs/heads/master` prints `4e927cc7cac77ca9ed9aeb7959cea838039d8d6a refs/heads/master`, so master is unchanged.

r1: 0C/8I/11M/5N (fold: I 4 applied, 3 partly, 1 stopped; M 11 filed; N 1 applied, 4 filed)
