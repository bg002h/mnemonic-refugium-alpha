# REVIEW-mr1-r103: re-check of the E53 fold after r102

Scope: commit `6b2f80d8`, which folds review r102's findings into
`design/SPEC_refugium_mr1.md` (`git diff 13833a8d 6b2f80d8`), and a
fresh pass over the whole E53 fold (`git diff f571f5f8 6b2f80d8`).
Every quoted text and behaviour claim was checked against the build
branch at `f4076278`: `design/SPEC_ERRATA_mr_v0_1.md` section E53,
`design/FOLLOWUPS.md` entries `mr-spec-pr24-current-command-flags` and
`mr-spec-pr25-28-build-residuals`, and the crates. The quotes were also
checked against `/mnt/project-files/spec-thread/next-fold/BUILD-NOTES-640a9aa.md`.
For r102's n2, the owner's choice of "no repository link", as relayed
by the project's coordinator on 2026-10-04, is accepted as the source.
Line numbers are those of the spec at `6b2f80d8`. The review-count
placeholders (`rNN`, `REVIEWCOUNTS`) were not reviewed.

Critical / Important / Minor / Nit: 0 / 0 / 3 / 2

## Resolution of r102's findings

| r102 | Status at `6b2f80d8` | Notes |
|---|---|---|
| I-1 | Resolved | 9649-9652 now say that "a word with `b`, `i` or `o` is never joined to a plate as a group", and that a list word of bech32 letters alone is a group and is joined. This matches `is_mk1_group` (`crates/mr-codec/src/plates.rs:213-218`) and `join_mk1_groups` (`plates.rs:275`). The mistyped-group exception that follows still reads correctly against `is_mistyped_mk1_group` (`plates.rs:236-252`). |
| I-2 | Resolved | 12117 and 12160 now quote "`--child N=<P>/<len>/<i>`" and "`--child N=<letter>/<len>/<i>`". These match `crates/mr-cli/src/export.rs:2078` and `2142`. No other printed `--child` remedy in the spec still uses `<n>`. The quotes at 7164, 7605, 12081 and 12119 describe the flag's grammar or the synopsis, which the §7 rule lets keep `<…>`. |
| M-1 | Resolved | (a) The bracket at 3544-3547 now gives each other match as a whole hint with its rerun clause. This matches `also` (`crates/mr-cli/src/seat.rs:265`) and the `SeedLanguageHint` format (`crates/mr-codec/src/error.rs:1202-1205`). (b) 3558-3569 now say that the recovery verbs warn with the first clause alone, add "; this run reads …" when they read the seed, and warn once for each match when they only warn. This matches `seat.rs:268-300`. |
| M-2 | Resolved | 10823 and 10974-10975 add the epoch-less condition, 11643-11644 add "alone on an epoch-less card", and 11657 drops "printed on every run". These match `crates/mr-cli/src/create.rs:2641-2644` and `crates/mr-cli/src/member.rs:503-509`. The `--compromised` case is still missing (new M-1). |
| M-3 | Resolved, with a residual | 11138-11141 now test every seat's key, as `create.rs:2398-2402` does. The parenthetical says that an md1-keyed seat's key is a record, which is true only when no key is bound to that seat (new M-3). |
| M-4 | Resolved | 10777-10778 match `crates/mr-codec/src/kits.rs:1636-1639`. |
| M-5 | Resolved | 5234-5235 match `plates.rs:994-1004`: the build names each declared fingerprint and gives no remedy. |
| n1 | Resolved | 5225-5226 read "M-e (choice 2), M-f". |
| n2 | Resolved | 13515-13516 cite the owner's choice as relayed by the coordinator on 2026-10-04. The build notes' "no repo link" agrees. |
| n3 | Resolved | 3369 reads "the role remedies' `NAME=heir:X` form". The build prints `--role NAME=heir:{0}` with the letter filled in (`error.rs:1588`), and the errata name the form so (E53 "batch N3" choice 9). |
| n4 | Resolved | 9950 and 10685-10686 read "`--first-hot-child <L>` needs `--hot-child <L>:WORDS` (WORDS: 12 or 24)". This matches `crates/mr-cli/src/create/hotrun.rs:209`, where `{l}` is the letter that `mr` fills in. |
| n5 | Resolved | 3586-3589 put the exception in the same parenthetical as the flag count, so there are no longer two parentheticals side by side, and "the warning below" now points forward correctly. The sentence reads correctly. |

## Checks that pass

- **The paragraphs that the r102 fold touched read correctly.** These
  were each read in full: the language hint (3540-3570), the consent
  exception (3582-3595), Foreign plates (5225-5235), the engraved-plate
  joining rule (9640-9660), the §7 capital-placeholder rule
  (9918-9955), the re-mint note (10770-10783), `create`'s output list
  and checklist (10820-10826, 10970-10977), the re-mint exception
  (11133-11146), `member --for-spend`'s heir line (11638-11658), the
  two `--child` quotes (12110-12162), the status entry (3330-3384) and
  Q7 (13512-13518). No sentence is broken, and none contradicts
  another, except as noted in M-1 below.
- **The fold's quoted texts that the earlier rounds did not list.**
  These match the build at `f4076278`:
  - The R3-2 refusal and warning (5197-5214, `error.rs:3051-3083`), with
    the remedy forms for a plate, a record and neither.
  - The missing-seat and earlier-set texts (5236-5244,
    `error.rs:3088`, `3121-3134`, `crates/mr-codec/src/seating.rs:3147-3175`).
  - The M-g bind hints (`create.rs:1078`, `plates.rs:1620-1625`) and the
    M-h note (`seating.rs:2194`).
  - The R3-4 refusal (9600-9603, `error.rs:1117`).
  - The R3-5 refusal, warning and history line (8026-8047,
    `error.rs:430-436`, `hotrun.rs:448-458`, `sibling.rs:1136-1147`), and
    the two passphrase lines (8310-8315, `hotrun.rs:614-621`).
  - The R3-1 texts: the seed-material refusal (`plates.rs:318`), the
    `--seeds` kind refusals (`crates/mr-codec/src/seeds.rs:1052-1072`,
    `error.rs:130`), the incomplete-plate refusal (`plates.rs:367-375`),
    and the `--keys` help (`create.rs:57`, `upgrade.rs:31`, `seat.rs:76`).
  - The split-seed refusal (`error.rs:119`).
  - The chunked-card refusals (4648-4661, `error.rs:2469`, `2484`,
    `2501`, `crates/mr-cli/src/common.rs:210`).
  - M-y and M-z (4965-4974, `crates/mr-codec/src/guard.rs:732-741`,
    `create.rs:634`, `1667`). One branch is not named; see n1.
  - M-i's placeholder (6332-6337, `seating.rs:3804-3812`).
  - The epoch-less scan lines (9119-9124,
    `crates/mr-cli/src/create/policy.rs:334-345`).
  - M-s and M-w (9837-9854, `create.rs:79`, `1473`,
    `crates/mr-codec/src/tip.rs:254-262`). The tenth-of-the-age
    condition matches `(off / 86_400) * 10 > age`.
  - The policy key map (10218-10226, `member.rs:345-358`).
  - The hand-out consent lines (10753-10762, `kits.rs:1817-1836`).
  - The re-mint note (10770-10783, `kits.rs:1614-1692`).
  - `address`'s `mr current` command (11929-11938,
    `crates/mr-codec/src/handout.rs:1033-1045`).
  - M-u (12025-12027, `crates/mr-codec/src/current.rs:336-356`).
  - The anonymous-pipe refusal (12705-12707, `export.rs:577`).
  - The `--next` remedies (12766-12767, 12775, `export.rs:1145`, `1169`).
  - M-q (13013-13017, `handout.rs:805`).
  - M-p (13070-13074, `member.rs:455-464`, `707-718`).
  - Step (3) and its destinations (13107-13134, `handout.rs:714-723`,
    `828-838`).
- **Claims against E53, FOLLOWUPS and the build notes.**
  - The §6 retirement of the given-tip text (9068-9072) matches the
    FOLLOWUPS "Also (review r2 N-r2-1)" and `guard::far_delays`'
    vestigial `upgrade_zero` (`guard.rs:1546-1569`).
  - The anonymous-pipe rule (12678-12712) matches item (5) of
    `mr-spec-pr25-28-build-residuals`, including the two amended
    clauses and `/proc/thread-self/fd/N`.
  - The `mr current` flags match `mr-spec-pr24-current-command-flags`.
  - Every choice that the status entry calls *default* is listed in
    E53's choice lists.

## Minor

**M-1 (11640-11657, 13134-13137, 13308-13311): a `--compromised` run
prints neither the migrate-on-spend advice nor the heir line, but the
fold's texts say otherwise.** In `member --for-spend --compromised`, the
build prints §7a's destination rule in place of both lines
(`crates/mr-cli/src/member.rs:499-510`). It also never computes the
heir's shape: `let shape = if a.compromised { None } …`
(`member.rs:482-486`). §7 `member` already says that `--compromised`
prints the destination rule "in place of the migrate-on-spend advice"
(11857-11858). The fold's texts contradict this:
- 13309-13311 says that `member --for-spend` prints the advice "on
  every run of a card with an epoch axis".
- 13136-13137 says that the advice is "printed on every run of a card
  with an epoch axis".
- 11640-11657 gives the heir line "on a run with the heir's shape", and
  lists the runs that get none, without `--compromised`. A port that
  follows this text would print the heir line on a compromised run when
  the given seeds have the heir's shape. That line tells the reader to
  sweep "to a wallet of your own", which is not what step (3)'s
  `--compromised` destination says.

Fix: at 11655-11656, write "a run given no seed, on a card with no
receivable epoch, or with `--compromised` (which prints the destination
rule instead, below) gets none". At 13136, write "printed on every run
of a card with an epoch axis but a `--compromised` one". At 13309-13310,
write "on every run of a card with an epoch axis, except with
`--compromised`, which prints the destination rule below in its place".

**M-2 (3382-3384): the status entry's list of open Build impact items
leaves out (5), which the FOLLOWUPS entry that the fold leaves open
still lists.** The entry says "Still open from the E50 to E52 entry:
Build impact (4), (6) and (9)". The entry closes items (1) and (5) of
`mr-spec-pr25-28-build-residuals` but not item (4). At `f4076278`, that
item (4) reads "Still open in the spec, not built: E50-E52 Build impact
(4) …, (5), (6) … and (9)'s `member --for-spend` tip check"
(`design/FOLLOWUPS.md:905`). The spec's list follows the build notes,
which leave (5) out. E50 to E52 Build impact (5) (3216-3217) is
"`upgrade`'s sweep `mr current` line carries `--min-lead` as the run's
and no `--accept-tip`". §6 (9169-9173) states the line this way, and
the build prints it so (`crates/mr-cli/src/create/uprun.rs:576-579`).
But since PR 24, `address`'s `mr current` command carries the run's
`--accept-tip` "so `mr current` … passes the same tip check"
(11932-11935), and `upgrade`'s line does not. Fix: either add (5) to
the open list ("Build impact (4), (5), (6) and (9)"), or close it
explicitly ("(5) is closed: §6 states `upgrade`'s sweep line as built,
with no `--accept-tip`"), so that the build thread can update its
FOLLOWUPS item (4) to match.

**M-3 (11138-11141; residual of r102 M-3): an md1-keyed seat given a
plate counts as a plate.** The fixed text says "(a record, an md1-keyed
seat's key included, proves no plate, …)", which says that an md1-keyed
seat's key is always a record. In the build, a key bound with `@i=` to
a seat that the md1 keys is accepted when it is the md1's xpub, and
that given key becomes the seat's input. Only a seat given no key takes
the md1's xpub as a record:
`out.push(Some(given.unwrap_or_else(|| KeyInput { … source: KeySource::Record, … })))`
(`crates/mr-cli/src/create/uprun.rs:249-266`). Suppose an `upgrade`
binds an mk1 plate with its fingerprint to every seat, the md1-keyed
seats included. Then every entry of `cold_inputs` is a plate, and the
build prints `REMINT_KEYED` (`create.rs:2398-2408`). A port that
follows the fixed text would treat the md1-keyed seats as records and
print `REMINT`. Fix: "(a record proves no plate, and so does an
md1-keyed seat given no key, which takes the md1's xpub as a record; a
hot seat, whose key is derived, counts as no plate)".

## Nit

**n1 (4966-4969):** M-y's list of bounds leaves out the time lock
below 500,000,000. The build has four branches: a time above
2,147,483,647, a time below 500,000,000 ("its `after(…)` is a time
below 500,000,000, the smallest `after()` time"), a height at
500,000,000 or above, and a height below 1 (`guard.rs:731-741`). The
errata list the same three that the spec lists (E53 M-y), so the spec
follows its source. Because the list reads as complete, a port could
leave out the fourth branch. Fix: add "; a time below 500,000,000, "the
smallest `after()` time"" before "a value below 1", and write "a height
below 1" in place of "a value below 1".

**n2 (6331-6333):** the fold edited this sentence (M-i), but its quote
still shows "`--seeds THEIR_SEED`" bare. The build prints
`--seeds \"THEIR_SEED\"` (`crates/mr-codec/src/seating.rs:3804`). §7's
blanket statement (9925-9927) covers such bare quotes, so a careful
port gets it right. Still, the line next to the new placeholder text
is the one a port would copy. Fix: quote it as printed, "`--seeds
"THEIR_SEED"`".
