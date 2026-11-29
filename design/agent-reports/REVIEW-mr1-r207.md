# REVIEW-mr1-r207: build readings of PRs 45 and 47, Q1 to Q19 (after the r206 fold)

Scope: `git diff fc676815 HEAD -- design/SPEC_refugium_mr1.md` (the whole
fold, 5ac8b7f5 and 13b30866), the status entry "Build readings of PRs 45
and 47, Q1 to Q19" (L5218-5353) and the r206 fold (`git diff HEAD~1
HEAD`). Checked against the build at
`origin/claude/project-thread-o0042a` (c9bca3e1): TRACE "Spec PR 45/47
build log" (reading 13 at L5174), `whole-diff-mr-pr45-r1.md` M-2,
`crates/mr-cli/src/common.rs` (`ask`, `ask_secret`),
`crates/mr-cli/src/create/hotrun.rs` (L417-433, the no-seat parent's
second passphrase) and `crates/mr-cli/src/verify/parentage.rs`.

Counts: 0 / 0 / 4 / 4

## r206 findings

| r206 | Fix in the fold | Verdict |
|---|---|---|
| I-1 | Build impact "(2) to (17): no behaviour change, but tests pinning the adopted texts not yet pinned", listing each (L5331-5338) | Fixed |
| I-2 | Seeds clause in §7 `verify` (L16002-16005), the gloss (L15207-15209) and the status entry (L5241-5244) | Fixed |
| M-1 | `--passphrase` added to §7's usage-error list (L13729-13731); `requires = "hot_record"` and its test in Build impact (1) | Fixed |
| M-2 | (13) reworded with its reason (L5263-5268); Build impact (13) mints V with `--hot @1` | Fixed. Agrees with build review r1 M-2 and TRACE reading 13 |
| M-3 | §9 Q43's folded list (L19013-19015) | Fixed |
| M-4 | Option (a): the parentage form gets a prompt; the gloss names it first | Fixed, with new gaps (M-1 to M-4 below) |
| M-5 | "which in this form asks for seed L's passphrase only" (L16007, L5232) | Fixed |
| N-1 | Check (e) reordered (L11649-11653) | Fixed |
| N-2 | Reasons for all three adoptions (L15223, L16033-16035, L16175-16177) | Fixed |
| N-3 | "(erratum, build readings of PRs 45 and 47, item 14: …)" (L4417) | Fixed |
| N-4 | "both in one change, so that no build mints `yes` without a sitting that takes it" (L5318-5319) | Fixed |

Lost text: none of substance. The only text dropped is the gloss's
"and type it again if `mr` asks" from 5ac8b7f5. Its case still occurs
(M-4).

Style: every added line in the whole fold is at most 74 characters
(counted in characters). No added line uses a gendered pronoun. No added
blockquote line starts with a list marker. Backticks and double quotes
balance in each changed paragraph. PASSPHRASE and SEEDS_YOU_HOLD are in
capitals. "No wire change." is present (L5353).

Key checks, end to end. The mint takes `yes` like `no` (§5c L11739,
§7 `create` L14629). The kit-notes line comes from the sitting (L14627,
L16175). The checklist gloss prints only with `yes` (L15215). The
sitting's prompt fires only with `yes` and when no `--passphrase` names
seed L (L5312-5313, L16006-16008). `upgrade --against` needs nothing
more, since the printed command carries both flags.

§7's secrecy rule (L13866-13869, "the passphrase prompt (§5c), read from
the terminal, keeps a passphrase out of [argv]") agrees with the new
caveat that a `--passphrase` "stays in the shell's history".

`create`'s comparison exists and fits. §5c L11364-11365 and "Questions
on stdin" L11383, L11394 say the second answer is "compared by
re-deriving the parent with it". The build does this with
`parent.passphrase_gives(&typed)` (hotrun.rs L427).

A prompt can run at the sitting. The build's `ask_secret` reads stdin
with the echo off on a terminal, and a pipe as it is. But stdin also
carries step (3)'s own-card answers. The text does not say how the two
share it (M-2).

## Minor

**M-1. The number of times a no-seat parent's passphrase is asked is
unclear: two or three times (L16045-16046 vs L16006-16015, L5311-5316).**
- The lead says the prompt asks "twice" for any parent with `yes`, and
  that with `--passphrase` "a no-seat parent's then asked a second
  time".
- Step (1) still says, with no route named, "a no-seat parent's
  passphrase is asked twice, as `create` asks it". With `--passphrase`,
  `mr` asks only once.
- Build impact (1) says "asks for seed L's passphrase at the terminal
  prompt, twice, …, and asks a no-seat parent's passphrase a second time
  as `create` does". A build that reuses hotrun.rs's no-seat check after
  the prompt asks a third time.

Fix. Step (1): "a no-seat parent's passphrase is asked twice, as
`create` asks it (§5c "Questions on stdin"): the prompt's two answers,
or a `--passphrase` value and one answer on stdin, never a third".
Build impact (1): "… and, when `--passphrase` gave it, asks a no-seat
parent's passphrase a second time as `create` does (on the prompt, its
second answer serves)".

**M-2. The text does not say how the sitting's prompt shares stdin with
step (3)'s own-card questions, or what an empty or missing answer does
(L16006-16015, L5311-5313; test list L5326-5327).**
- The build's prompt (`common::ask_secret`) reads stdin, as the
  own-card answers do. Step (3) asks those "on stdin in §5c's order".
- The spec calls it "the terminal prompt". It does not say that the
  prompt comes first, that a pipe is read as it is (create's "Questions
  on stdin" rule), or what end of input or an empty answer does.
- The test "none given refused (the `--hot-parent-passphrase yes`
  mismatch text)" can no longer be built as written. With `yes` and no
  `--passphrase`, the prompt now runs, so "none given" means an empty
  answer or end of input.

Fix (§7 `verify`, after "…compared as `create` compares a no-seat
parent's"): "; the prompt reads stdin, as `create`'s questions do (a
pipe or file read as it is), before step (1) and so before step (3)'s
own-card questions; an empty answer is seed L without a passphrase,
refused by step (1)'s `--hot-parent-passphrase` mismatch text, and no
answer is refused (exit 1), "seed <L>'s passphrase was asked for on
stdin, and none was given"". In Build impact (1), replace "none given
refused" with "an empty prompt answer refused (the mismatch text), and
end of input at the prompt refused".

**M-3. No text is given for refusing two prompt answers that differ
(L16008-16009; test L5324-5325).**
`create`'s build text for a differing second answer says "nothing on the
card would catch it" (hotrun.rs L428-429). That is false at the sitting
for a seated parent, which step (1) checks against its seat. The new
test "two prompt answers that differ refused" pins no text, so the build
would likely reuse `create`'s text.

Fix (§7 `verify`): "… two answers that differ refused (exit 1), "seed
<L>'s passphrase, typed a second time, differs from the first: give it
again" (*default*: `create`'s "nothing on the card would catch it" is
not true of a seated parent)". Name that text in the Build impact test.

**M-4. The gloss no longer warns that the `--passphrase` route asks
again for a no-seat parent (L15216-15218, L5252-5255).**
The gloss reads "give seed <L>'s passphrase when `mr` asks for it,
twice, or with `--passphrase <L>=PASSPHRASE`, …, which then stays in the
shell's history". A creator who takes the second branch for a parent
that fills no seat is then asked on stdin with no warning. 5ac8b7f5's
"and type it again if `mr` asks" covered this, and the r206 fold dropped
it.

Fix (gloss and status entry): "…, which then stays in the shell's
history, and type it again if `mr` asks".

## Nit

**N-1. "Twice" for a parent that fills a seat has no reason
(L5231, L16008, L11735).**
`create` asks a seated parent once. Step (1) checks seed L at the
sitting against its seat's fingerprint. Fix: add "(twice: the echo is
off, and for a parent that fills no seat nothing on the card checks the
answer; one rule for every parent)" to the *default*.

**N-2. The per-seed checklist line says `mr verify` takes no passphrase
(L13013-13015), which is no longer true.**
The line reads "while `mr verify` takes no passphrase (§7 `verify`)" and
"which `mr verify` cannot take yet". The parentage form now takes seed
L's passphrase. Fix: "while `mr verify`'s card form takes no passphrase"
and "which `mr verify`'s card form cannot take yet". The printed text is
unchanged in a record run's checklist, since seed L is not given to
that `create`. So this is spec prose only, or the printed text as an
erratum.

**N-3. The text does not say whether a `--passphrase` for another seed
is refused before the prompt asks (L16018-16022).**
Fix: "a `--passphrase` value for another seed is refused (exit 1),
before any prompt, …".

**N-4. §9 Q44 says §5c gives `verify` `--passphrase` (L19037-19040),
while §7 now makes the card form's `--passphrase` a usage error.**
Fix (Q44): "… what is missing is in the build: the `--passphrase` flag
and the prompt for the read verbs (the parentage form's seed L excepted,
build readings of PRs 45 and 47, item 1; the card form's `--passphrase`
a usage error until then, §7)".
