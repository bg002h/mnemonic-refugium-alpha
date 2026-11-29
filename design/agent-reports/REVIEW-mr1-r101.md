# REVIEW-mr1-r101: the build errata E53 fold

Scope: the diff of commit `219388ad` against its parent `f571f5f8`
(origin/master) in `design/SPEC_refugium_mr1.md`. The commit folds
the build's errata E53 (journeys round 3 fix list, R3-1 to R3-7, the
Minors batches N1 to N3 and the whole-diff Minors reviews r1 and r2),
the anonymous-pipe heir-file rule, the build FOLLOWUPS
`mr-spec-pr24-current-command-flags` and
`mr-spec-pr25-28-build-residuals`, and the Q7 SLIP-0173 filing. Every
quoted text and behaviour claim was checked against the build branch at
`f4076278` (`design/SPEC_ERRATA_mr_v0_1.md` section E53, `design/FOLLOWUPS.md`,
and the crates), and against
`/mnt/project-files/spec-thread/next-fold/BUILD-NOTES-640a9aa.md`. Line
numbers are those of the spec at `219388ad`. The review-count
placeholders (`rNN`, `REVIEWCOUNTS`) were not reviewed.

Critical / Important / Minor / Nit: 0 / 2 / 12 / 5

## Checks that pass

- **Step (3) of the printed recipe (13061-13075)** matches
  `handout.rs:828-838` at `f4076278` word for word, the `{}` being
  DESTINATION. The four DESTINATION texts (13077-13087) match
  `SweepTo::destination` (`handout.rs:712-726`), and the selection
  (compromised, then the heir shape `Some(true)`, `Some(false)`,
  `None`) matches `member.rs:487-496`. Keeping `HEIR_SWEEP` after
  migrate-on-spend matches `member.rs:507-509` (batch I-a choice 1).
- **R3-2 (5171-5207).** The refusal head and the three remedies match
  `error.rs::fp_mistyped_text` (3053-3081). The `create` warning and
  the `upgrade` warning's substance match `seating.rs:3596-3600`. The
  "Not compared" cases and the passphrase reasoning match the errata.
- **R3-4 (9571-9580).** The (a0) text matches `error.rs:1117`. The
  scope (the three read verbs, keyed seats only, `apply_bindings` kept
  for the recovery verbs) matches batch I-b choice 3.
- **R3-5 (8001-8026, 8285-8290).** The disproved-history refusal
  matches `error.rs:430-436` in both passphrase forms. The
  `--first-hot-child` warning matches `hotrun.rs:448`. The history line
  matches `sibling.rs:1136`. The two passphrase lines match
  `hotrun.rs:616` and `hotrun.rs:620`. `HotOnCardNotGiven` is resolved
  first (`history.rs:790`).
- **R3-7 (3539-3558).** The hint head matches `error.rs:1203` (except
  the placement of the "also" clause, M-5). The run-reading warning
  matches `seat.rs:299`. Refusal in the read verbs and reading in the
  recovery verbs match `seat::language_fold`. The known-fingerprint set
  matches `seat.rs:241-252`.
- **R3-1 and n1 (9614-9661).** The incomplete-plate refusal matches
  `plates.rs:370`. The `--keys` help matches `create.rs:57`,
  `upgrade.rs:31` and `seat.rs:76`. The `--keys` seed-material text
  matches `plates.rs:318` and `seeds.rs::looks_like_seed`. The mk1
  plates' 1-based numbering matches `plates.rs:362-365`.
- **Chunk refusals (4633-4647).** These match `error.rs:2469`, `2484`
  and `2501`, and `common.rs:210`, with the note from
  `error.rs:3257-3262`.
- **The slot-table texts (4950-4959) and the tip texts (9808-9825).**
  The slot-table texts match `guard.rs:732`, `guard.rs:738`,
  `create.rs:634` and `create.rs:1665-1671` (threshold 100). The tip
  texts match `tip.rs:254-262` (threshold a tenth of the age) and the
  `getblockchaininfo` help in `create.rs:76-79`, `handout.rs:16-19`,
  `upgrade.rs:45-48`, `export.rs:773` and `create.rs:1473`.
- **The `--seeds` shell-split refusal (9899-9907)** matches
  `error.rs:118-119`. The rerun lines (13023-13027, 13045-13046) match
  `member.rs:455-465` and `quoted_keys` (`member.rs:707-718`).
- **The policy-key map (10181-10190)** matches `member.rs:345` and
  `member.rs:356`. The `current` row texts (11979-11981, 11999-12003)
  match `current.rs:338-350` and `current.rs:219-226`.
- **The hand-out consent line (10713-10724)** matches
  `kits.rs:1773-1835`, including "needs no consent at present" and the
  later-reorder clause. The re-mint note's words match `kits.rs:1689`.
- **The `mr current` command (11880-11892)** matches
  `handout::current_command` (`handout.rs:1033-1048`) in order and
  form. `--min-lead` is printed only when it differs from 30
  (`address.rs:165`).
- **The anonymous-pipe rule (12631-12672)** matches `anon_pipe_fd`,
  `fd_access_mode`, `dup_fd`, `heir_check` and `write_heir`
  (`export.rs:245-345`, `488-580`), including the refusal text
  (`export.rs:577`). The rule is Linux only. `/proc/thread-self/fd/N`
  is classified as its target, because the parent is compared with
  `canonicalize("/proc/self/fd")`. Both clauses that FOLLOWUPS (5)
  names are amended.
- **§6 epoch 0 (9029-9033).** `window_tests_at_zero` (`guard.rs:652`)
  admits epoch 0 only on slot 0, where nothing is measured. On other
  rows epoch 0 enters only as the first receivable epoch. The retired
  text is therefore dead, and `upgrade_zero` is vestigial as
  `guard.rs:1546-1549` says.
- **Q7 (3902-3904, 13463-13467, 13955-13956).** PR 2072 is `mt` and
  PR 2073 is `mr`, filed 2026-10-04. md and mk were registered by PRs
  2011 and 2012. This agrees with the build notes.
- **Status, Build impact (8) and (10).** (8) is built
  (`current_command`, `migrating_lines`). (10) is built:
  `heir_plan` refuses `Fifo { owner }` of another user
  (`export.rs:192-196`). Build impact (4), (6) and (9) are still open,
  which agrees with the build notes. The choice citations checked
  (I-a 1 to 4, I-b 1 to 5, N1 1, 3 and 4, N2 1 to 9, N3 1, 3 and 4,
  fold r1 M5 with choice 1, fold r2 N3 with choice 1) are correct.

## Important

**I-1 (11097-11103): `upgrade`'s exception to the re-mint line is
mis-quoted.** The spec says that `upgrade` "prints "every key given is
an mk1 plate that carries its own: those plates verify"". The build's
whole line is longer.
`crates/mr-cli/src/create/uprun.rs:506`:
`pub const REMINT_KEYED: &str = "this card now declares fingerprints
(the md1 declared none) and every key given is an mk1 plate that
carries its own: those plates verify";`
The errata's "The other text reads …" (E53 Minors fold r1 M7) quoted
only the tail, and the fold copied it as if it were the whole printed
line. A port that copies the spec would print a different line, and
the status entry's claim that "every folded text is the build's at
`f407627`" fails here. Fix: quote the whole line, "this card now
declares fingerprints (the md1 declared none) and every key given is
an mk1 plate that carries its own: those plates verify".

**I-2 (9913-9918, 9584, 9915-9916, 10648, 12719-12720, 12728;
status 3363-3372): the capital-placeholder change was neither folded
nor listed as not restated, and the spec still quotes the old
`<…>` texts.** The E53 batch N3 nits ("Printed placeholders are
capitals (`--slots FILE`, `--sibling CARD`, `--next 0:ENTRY`,
`LETTER/LEN/I:P:0`, `--role NAME=ROLE[:LETTERS]`, `LETTER:12`, and the
`@i=KEY` forms)") and fold r2's **Placeholders** (fence lifted)
changed printed remedies that this spec quotes or rules on. The
build's texts at `f4076278` are:
- `crates/mr-cli/src/create.rs:1035`: "…: create takes every key as
  `@j=KEY`, in the numbering the template was typed in: `--keys …`".
  The spec has `@j=<key>` at 9584, and at 9916 it lists that text as
  one that keeps `<…>`.
- `crates/mr-cli/src/create.rs:1610`: "{what}: expected @j=WORD". The
  spec lists "expected @j=<word>" as keeping `<…>` (9915-9916).
- `crates/mr-cli/src/create/hotrun.rs:209`: "`--first-hot-child {l}`
  needs `--hot-child {l}:WORDS` (WORDS: 12 or 24): it attests the
  history of the hot child's parent". The spec quotes
  "`--first-hot-child L` needs `--hot-child L:<12|24>`: it attests …"
  (10648).
- `crates/mr-cli/src/export.rs:1145`: "… name it with `--next 0:ENTRY`
  (an entry as the checklist prints it, or a discovery account's
  `LETTER/LEN/I:P:0`)". The spec quotes `--next 0:<entry>` and
  `<letter>/<len>/<i>:<p>:0` (12719-12720).
- `crates/mr-cli/src/export.rs:1169`: "… name it with `--next
  0:LETTER/LEN/I:P:0`". The spec quotes `--next
  0:<letter>/<len>/<i>:<p>:0` (12728).
- `crates/mr-codec/src/error.rs:1519` and `crates/mr-cli/src/common.rs:93`:
  "write `--role NAME=ROLE[:LETTERS]`", and `crates/mr-codec/src/export.rs:696`:
  "`--next K:PREFIX:E/S`". The §7 rule (9913-9915) still says that
  "a grammar with alternatives or optional parts
  (`<letter>/<12|24>/<i>`, `--role <name>=<role>[:<letters>]`, `--next
  <k>:<digest prefix>:<e>/<s>`)" and "a statement of a value's form
  ("expected @j=<word>", "create takes every key as `@j=<key>`")" keep
  `<…>` in printed remedies.

The status entry's list of "Message changes the spec quotes nowhere"
names "the role remedies", but the spec does quote their grammar in
its rule, and the list leaves out the placeholder change entirely. A
port that follows §7's rule would print `<…>` where the build prints
capitals. That is exactly the shell-redirection hazard the rule exists
to prevent. Fix:
- Amend the §7 rule (9913-9918): printed remedies use capitals for
  grammars and value forms too, and only the parser's value names, the
  synopses and this spec's own <net>-style fills keep `<…>`. Cite E53
  batch N3 nits and fold r2 Placeholders, *default*.
- Requote 9584, 10648, 12719-12720 and 12728 in the build's words.
- Add the placeholder change to the status entry's list of folded
  items.

## Minor

**M-1 (9894-9898, against 3603): the blanket "every printed `--seeds`
placeholder is double-quoted" goes further than the build.** The new
sentence says that "this spec's command texts that show a bare
`--seeds` placeholder are printed so". The build still prints one
`--seeds` placeholder unquoted:
`crates/mr-cli/src/create/seedrun.rs:54`: "… check it with `mr verify
{} --network {network} --seeds MS1_PLATE`, not the words". The spec
quotes this unquoted at 3603. Under the blanket clause a port would
print `"MS1_PLATE"`. The errata's M-k list does not include it, since
an ms1 plate is one shell word. Fix: limit the clause to placeholders
that stand for seed words ("… a placeholder a seed's words replace;
`MS1_PLATE`, one ms1 string, stays bare"), or record the quoting of
`MS1_PLATE` as a build change.

**M-2 (9636-9640): the `--seeds` key-or-card refusal gives one remedy
for every kind.** The spec says that a `--seeds` value that is "an mk1
plate, a record, a binding, a bare xpub or an mr1 or md1 string is
refused "seed <n>: this value is an mk1 plate: keys go in `--keys`,
and `--seeds` takes ms1 plates or seed words", naming its kind". For a
card string the build gives a different remedy:
`crates/mr-codec/src/seeds.rs:1069-1073`: `"an mr1 or md1 card
string", "a card is given as the verb's card, not in `--seeds`"`, and
the format is `"seed {n}: this value is {what}: {remedy}"`
(`error.rs:131`). Read as written, the spec tells a card's holder that
"keys go in `--keys`". Fix: add "; an mr1 or md1 string reads "seed
<n>: this value is an mr1 or md1 card string: a card is given as the
verb's card, not in `--seeds`"".

**M-3 (9094-9098; 13259-13261, 13088-13090, 11598-11599): the
epoch-less text is mis-attributed, and migrate-on-spend is still
"printed on every run".**
(a) "it reads "epoch 0 only (this card has no epoch axis)"" reads as a
replacement line. In the build it is the inside of the heir's default
scan line. `crates/mr-cli/src/create/policy.rs:332-335`: "the heir's
default scan: epoch 0 only (this card has no epoch axis), {…}". The
exhaustive line becomes "1 epoch" (`policy.rs:341`).
(b) The build drops migrate-on-spend on an epoch-less card in both
places it prints it. One is `member --for-spend`
(`crates/mr-cli/src/member.rs:504-506`, `if ev.axis().has_axis()`).
The other is `create`'s closing checklist (`create.rs:2641-2644`). But
§7a "Migrate on spend" (13259-13261) still says "`create` prints it in
its closing checklist and `member --for-spend` prints it on stderr on
every run". The new step (3) text (13089) says "that advice, printed
on every run". §7 `member` (11598) says "With `--for-spend` it prints
the migrate-on-spend advice" with no condition.

Fix: at 9094-9098, write "the heir's default scan line reads "the
heir's default scan: epoch 0 only (this card has no epoch axis), …"
and the exhaustive scan "1 epoch"". At 13259-13261 and 11598, add
"(not on an epoch-less card, which has no older epoch, *default*, E53
N3 nits)". At 13089, write "printed on every run of a card with an
epoch axis".

**M-4 (3570-3577, against 3549-3553): the consent rule has no
exception for R3-7's run reading.** §1a's unchanged rule says that
"every verb that takes `--seeds` refuses a seed it would derive in
another language … unless given `--accept-seed-language <n>`". The new
text has `export` and `member --for-spend` "read the seed in that list
for the run without `--accept-seed-language`" (`seat.rs:296-304`: the
seat is read after `consent_warning`, and no consent flag is checked).
The two rules disagree, and nothing marks which one wins. Fix: at
3576, add "(except the recovery reading of a `0x00` plate under the
language hint above, which prints this warning and needs no flag, E53
R3-7, batch I-b choice 5)".

**M-5 (3539-3544): the "also matches" clause is unquoted and
misplaced.** The spec closes the quote and adds "naming any other list
that also matches". In the build that clause sits inside the text,
before "; read in English", with its own words.
`crates/mr-codec/src/error.rs:1203-1204`: "…--accept-seed-language
{seed}`{}; read in English, …", where `{}` is "; it also matches: {…};
name the list the plate was made in". A port would append it at the
end with its own wording. Fix: write the quote as "… `--seed-language
<n>=<language> --accept-seed-language <n>`[; it also matches: <seed n
matches seat i when read as L>; …; name the list the plate was made
in]; read in English, …", the bracket printed in the read verbs only
when other lists match (E53 N1 m6).

**M-6 (5228-5231): the off-path binding hint is quoted in `create`'s
form only.** The spec quotes "it is the path of typed @1: bind it
`@1=`" for `create`, `verify` and the recovery verbs, "in the
numbering of the verb". The other verbs print another sentence.
`crates/mr-codec/src/plates.rs:1620`: "; it is seat @{j}'s path: bind
it `@{j}=`", and for a shared path, `plates.rs:1625`: "; it is the
path of seats {}: bind it to one of them ({})". Only `create` uses the
typed form (`create.rs:1078`). Fix: quote both forms. `create` prints
"it is the path of typed @<j>: bind it `@<j>=`". The other verbs print
"it is seat @<i>'s path: bind it `@<i>=`", or "it is the path of seats
…: bind it to one of them (…)" when seats share the path.

**M-7 (5211-5213, against 5148-5160): M-f's scope is not stated.**
"A plate whose fingerprint no seat at its path declares is refused
naming both fingerprints and the re-mint line" has no verb scope.
Unchanged §4 (5148-5160) has the recovery verbs seat a plate whose
fingerprint differs from the card's, with the card's fingerprint and a
warning. The build's refusal is in the seating rule
(`crates/mr-codec/src/plates.rs:965-990`; rows
`jf3_mf_foreign_fingerprint_named` and
`jf3_mf_wrong_fingerprint_plate_names_both`, both `verify`). It
applies to records too ("give the seat's record with fingerprint …").
Fix: write "… is refused, outside the recovery verbs (which keep §4's
fingerprint-disputed warning), naming both fingerprints and, for a
plate, the re-mint line (for a record, the record to give)".

**M-8 (12645-12647): "a terminal or a pipe is written through" is now
too broad.** Under the new rule, stdout redirected to another user's
named FIFO is refused. Its `/proc/self/fd/1` link names the FIFO's
path, not `pipe:[…]`, so `heir_plan` refuses `Fifo { owner }`
(`export.rs:192-196`). The spec's next sentences say this ("A named
FIFO of another user stays refused, even through a link or
`/dev/fd`"). The amended clause still says that any pipe is written
through. Fix: "a terminal, an anonymous pipe or a FIFO of the user's
own is written through".

**M-9 (10731-10743): the re-mint note sits in the creator-kit list.**
The note is "in every kit, after the network line". It is inserted
among the creator's kit items (between the chosen-material cap and the
§1a secrets lines), before the network line is introduced at
10744-10745. That sequence conflicts with the placement rule at
10785-10801. The build puts it in `run_lines` right after the network
line (`crates/mr-codec/src/kits.rs:1703-1706`), in every kit of a
`create` or `upgrade` run. Fix: move the sentence after the "network:
<net>; …" quote in the **every kit's notes** sentence ("…, then how to
re-mint a lost card: …"), and mark it `upgrade`'s kits too.

**M-10 (9710-9714, 13059-13060, 13931, 13937; status 3372-3378): stale
"build change" markers remain.** At `f4076278` the following are
built:
- `member`'s canonical strings (`member.rs:473`, E50 to E52 Build
  impact (11)). 9710-9714 still say "the build at `65f45c0` echoes …:
  a build change".
- The step (3) lead with `sendall` (`handout.rs:828`). 13059-13060
  still say "a build change (status), the build at `91a1ec2` still
  leading with `walletcreatefundedpsbt`", which contradicts the quote
  that now follows it.
- `"fee_rate":FEE_RATE` (§9 Q42 at 13931 and 13937 still say "a build
  change (status)").
- `--network main` in `plates.rs` (E50 to E52 Build impact (2); no
  "`--network mainnet`" in `crates/*/src` at `f4076278`).

The status entry supersedes only (8) and (10). Fix: drop the stale
"a build change" clauses at 9710-9714, 13059-13060, 13931 and 13937
(or turn them into "built"), and extend the status sentence: "This
entry supersedes the E50 to E52 entry's Build impact (2), (8), (10)
and (11), and the Build impact of the Q42 entries, all since built."

**M-11 (3375-3376): "the two FOLLOWUPS above close" claims too much.**
`mr-spec-pr25-28-build-residuals` holds items that are not the spec
thread's. (2) needs a Core run. (3) is the TRACE recount. (4) is the
open E50 to E52 Build impact. The entry itself is cited "(items (1)
and (5))" at 3341. Fix: "so `mr-spec-pr24-current-command-flags` and
items (1) and (5) of `mr-spec-pr25-28-build-residuals` close".

**M-12 (11892): wrong citation for the built `mr current` command.**
"(built, E53 batch N3 M-v)" credits the command's `--min-lead` and
`--accept-tip` to M-v. They were built in the spec PR 24 build, review
r1 M-4 (`handout.rs:1021-1032` doc comment; FOLLOWUPS
`mr-spec-pr24-current-command-flags`). M-v only made `current` print
the same lines. Fix: "(built, the PR 24 build's review r1 M-4;
FOLLOWUPS `mr-spec-pr24-current-command-flags`)".

## Nit

**n1 (13082-13083):** "a run that cannot be told (plates alone, or no
receivable epoch at the tip)". The build's test is "no seed is
seated" (`handout::heir_shape` returns `None`; `SweepTo::Unknown` "A
run given no seed"). Records alone, or a seed that seats nothing, fall
there too. Write "(no seed seated: plates or records alone, or no
receivable epoch at the tip)".

**n2 (9622-9632):** "a word with `b`, `i` or `o` is never joined to a
plate", followed by "but a piece … that … holds a `b`, `i`, `o` or `1`
… is joined like a group", reads as a contradiction until the reader
sees that "word" means a seed-list word. Write "a seed-list word (any
list) is never joined", so the n1 exception reads cleanly.

**n3 (5208, 11102-11103, 9097-9098):** choice numbers are missing
where the convention gives them. M-e is batch N1 choice 2. The re-mint
departure is Minors fold r1 choice 2 and fold r2 choice 2. The
epoch-less departure is Minors fold r1 choice 3. Add them.

**n4 (13465-13466):** "no repository link, the repository being
private". The build notes say only "no repo link". The reason is not
sourced. Drop the clause or cite its source.

**n5 (5194-5195):** the recovery warning's quote "<fp> (the seed's) is
used in the descriptors, not <fp'>" stops before the build's ", and
the seat is fingerprint-disputed; <remedy>" (`error.rs:3076`). Quote
the whole clause, so that a port reproduces it.
