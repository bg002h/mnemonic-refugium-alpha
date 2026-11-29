# REVIEW-mr1-r102: re-check of the E53 fold after r101

Scope: commit `13833a8d`, which folds review r101's findings into
`design/SPEC_refugium_mr1.md` (`git diff 219388ad 13833a8d`), and a
fresh pass over the whole E53 fold (`git diff f571f5f8 13833a8d`).
Every quoted text and behaviour claim was checked against the build
branch at `f4076278` (`design/SPEC_ERRATA_mr_v0_1.md` section E53,
`design/FOLLOWUPS.md` entries `mr-spec-pr24-current-command-flags` and
`mr-spec-pr25-28-build-residuals`, and the crates), and against
`/mnt/project-files/spec-thread/next-fold/BUILD-NOTES-640a9aa.md`. For
r101's I-2, the whole spec at `13833a8d` was searched for printed-remedy
quotes that still use `<…>` where the build prints capitals. Line
numbers are those of the spec at `13833a8d`. The review-count
placeholders (`rNN`, `REVIEWCOUNTS`) were not reviewed.

Critical / Important / Minor / Nit: 0 / 2 / 5 / 5

## Resolution of r101's findings

| r101 | Status at `13833a8d` | Notes |
|---|---|---|
| I-1 | Resolved | 11126-11128 now quote `uprun.rs:506` (`REMINT_KEYED`) word for word. The exception's scope is still slightly off (new M-3). |
| I-2 | Resolved, with a residual | The §7 rule (9933-9947) now puts grammars and value forms in capitals, and each example matches the build (`common.rs:93`, `error.rs:1519`, codec `export.rs:673` and `696`, `create.rs:1035` and `1610`, `hotrun.rs:209`, cli `export.rs:1145` and `1169`). 9601, 10674, 12750-12751 and 12759 are requoted correctly. The status entry (3351-3352) names the change. The sweep found two `--child` quotes the fix did not reach (new I-2). |
| M-1 | Resolved | 9915-9917 exempt `MS1_PLATE`, which `seedrun.rs:54` prints bare. |
| M-2 | Resolved | 9654-9658 match `seeds.rs:1069-1073` and `error.rs:131`. |
| M-3 | Partly resolved | (a) is resolved: 9111-9113 match `policy.rs:332-345`. (b) is resolved at 9111, 11627, 13118-13119 and 13293-13295, but 11640 still says the advice is "printed on every run" (new M-2). |
| M-4 | Resolved | 3580-3583 add the exception. The parenthetical reads awkwardly (new n5). |
| M-5 | Resolved in placement | The "also matches" clause now sits where `error.rs:1203-1204` prints it. The bracket's element is described too narrowly, and the recovery verbs' warning is not this text (new M-1). |
| M-6 | Resolved | 5243-5247 match `create.rs:1078` and `plates.rs:1620`, `1625`. |
| M-7 | Resolved | 5223-5226 match `plates.rs:965-990` for one seat at the path. The form for several seats at the path differs (new M-5). |
| M-8 | Resolved | 12676-12678 match `heir_plan` (`export.rs:186-196`). |
| M-9 | Resolved | The re-mint note is now in the **every kit's notes** sentence (10757-10773), between the network line and the member (E, 0) line, as `kits.rs:1703-1706` orders them. The trailing "`upgrade`'s kits too" now covers all three lines, which matches `create.rs:2250`, a path that `upgrade` shares. The sentence reads correctly. |
| M-10 | Resolved | 9730-9732, 13090, 13964 and 13971 now say "built". The status entry (3374-3376) supersedes (2), (8), (10) and (11), and the Build impact of both Q42 entries. Each item is in the build at `f4076278` (`member.rs:466-468`; no "`--network mainnet`" in the crates' sources; `handout.rs:768` and `828`). No stale "build at" marker remains outside the status entries. |
| M-11 | Resolved | 3377-3379. |
| M-12 | Resolved | 11921-11922. |
| n1 | Resolved | 13112-13113 match `heir_shape` (`handout.rs:513-515`, `539-541`). |
| n2 | Not resolved: the fix is wrong | See new I-1. |
| n3 | Resolved | The choice numbers were added. The placement at 5219 is ambiguous (new n1). |
| n4 | Not resolved | "the repository being private" became "owner's ruling", which no source supports (new n2). |
| n5 | Resolved | 5204-5205 match `error.rs:3076`. |

## Checks that pass

- **The moved re-mint note (10757-10773).** It reads as one sentence:
  the network line, "then" the re-mint note with its *default*
  citation, "and" the member (E, 0) line, then "`upgrade`'s kits too".
  The creator-kit list before it (10753-10756) still closes correctly
  on "the chosen-material cap (§5c); the secrets on no plate …". The
  quoted text matches `kits.rs:1689-1692` and the one-slot item
  matches `kits.rs:1646-1647` (but see M-4).
- **The capital-placeholder rule (9933-9952).** Each quoted example
  is the build's exact text. The rule's list of what keeps `<…>`
  (usage hints, `printf '%s\n' '<json>'`, the parser's value names,
  the synopses, and values `mr` fills in) agrees with E53 fold r2
  **Placeholders** ("Left as they are, not remedies: the clap
  `value_name`/synopsis grammars …").
- **The rest of the I-2 sweep.** No other quoted printed remedy uses
  `<…>` for a value the reader fills in where the build prints a
  capital. The checked quotes were `--slots FILE` (`create.rs:707`),
  `--sibling CARD` (`create.rs:1482`), `LETTER:12` (`hotrun.rs:32`,
  `error.rs:367`), `@i=KEY` (`uprun.rs:162`, `keys.rs:60`), "needs the
  keys: --keys MK1_PLATES or --seeds SEEDS", and `LETTER#FINGERPRINT`
  (`create.rs:514`). The spec quotes none of them. The quotes that keep
  `<…>` (`@i=<key>` at 11212, `--first-hot-child <L>` at 8004-8028,
  `--retire-child <L>/<len>/<i>` at 7621) are values `mr` fills in,
  and the rule allows them. The one exception is the `--child` quotes
  (I-2).
- **The fold's texts that r101 did not list.** These match the build:
  - R3-2's `create` warning (5212-5217, `seating.rs:3600`).
  - The M-u row text (12010-12011, `current.rs:348`).
  - The M-q join sentence (12999-13001, `handout.rs:805`).
  - The M-p rerun quoting (13054-13058, `member.rs:453-464` and
    `quoted_keys` at `member.rs:707-718`), with seeds as `"SEED_1,…,SEED_k"`.
  - The lone-`mr1` refusal (4652-4653, `common.rs:210`).
  - The R3-5 passphrase lines (8301-8306).
  - The `create` `mk encode` lines without `--group-size 0` (no
    `group-size` in the cli's printed texts).
  - The M-w tip text (9837-9843).
  - The anonymous-pipe rule and its refusal (12660-12697).
- **The status entry** names every folded area. Its "Still open: (4),
  (6) and (9)" agrees with the build notes. The claim that the Q42
  Build impact items are built is correct: `handout.rs:768` has
  `"fee_rate":FEE_RATE`, and `handout.rs:828-838` leads with
  `sendall` and names `fee_rate` for `walletcreatefundedpsbt`.

## Important

**I-1 (9639-9642): the n2 fix makes a false rule about seed-list
words.** The fixed text says that "a group holds no `1`, so an ms1 or
mr1 string, a record (`[`), a binding (`@`) or a seed-list word (of any
list) is never joined to a plate". In the build, a list word whose
letters are all bech32 data characters is a display group, and it is
joined. `crates/mr-codec/src/plates.rs:213-218` (`is_mk1_group`) tests
only for bech32 data characters and separators. `join_mk1_groups`
(`plates.rs:275`) joins any piece for which `is_mk1_group(p) ||
is_mistyped_mk1_group(p)` holds, after an mk1 string. Only the
mistyped-group branch excludes list words (`plates.rs:249-251`,
`looks_like_seed(s).is_none()`). So "acted", "cactus" or "lava" after a
plate is appended to the string and refused as a checksum failure, not
kept as a separate piece. A port that follows the fixed text would keep
such words apart and print a different refusal. The old text, "a word
with `b`, `i` or `o`", was correct, and the build's own comment uses
those words (`plates.rs:210-212`). r101 n2 only asked for the n1
exception to read cleanly. Fix: restore "a word with `b`, `i` or `o`"
and say how the exception differs: "… or a word with `b`, `i` or `o` is
never joined to a plate as a group (a list word of bech32 letters alone
is a group and is joined, as any group is), …; but a piece of at most
10 letters and digits that … is no word of any seed wordlist and holds
a `b`, `i`, `o` or `1` … is joined like a group".

**I-2 (12101, 12103-12104, 12144): two `--child` remedies are quoted
with `<n>`, but the build prints `N`.** The build prints both remedies
with the capital N, which the reader fills in:
- `crates/mr-cli/src/export.rs:2078`: "… give the child's own words with
  `--seeds` and `--child N={l}/{}/{index}`".
- `crates/mr-cli/src/export.rs:2142`: "seed {l} not given: if you hold
  this child's own plate, rerun with `--child N={l}/{}/{index}`".

The spec quotes them as "`--child <n>=<P>/<len>/<i>`" (12101) and
"`--child <n>=<letter>/<len>/<i>`" (12144). Under the §7 rule (9952),
`<n>` marks a value that `mr` fills in, so a port would print a seed
number, or a literal `<n>`, which the shell reads as a redirection.
The §7 rule itself lists `--child N=A/24/0` as a capital (9932).
§7 `export`'s missing-seat text quotes the same remedy correctly
(12732, 12736: "`--child N=<P>/<len>/<i>`"). This is the residual of
r101 I-2 that the task's sweep looks for. The texts are older than
E53 (`b5d98a88`, "remedy fragments in capitals"). Fix: write
"`--child N=<P>/<len>/<i>`" at 12101 and "`--child
N=<letter>/<len>/<i>`" at 12144. Line 12103 is prose about the flag's
grammar and may keep `<n>`.

## Minor

**M-1 (3542-3560): R3-7's hint is described too narrowly in the
bracket, and the recovery verbs' warning is not the quoted text.**
(a) Each item after "it also matches:" is a whole hint, rerun clause
included: `also` is `matches.iter().skip(1).map(|m| m.hint())`
(`crates/mr-cli/src/seat.rs:265`). `LanguageMatch::hint`
(`crates/mr-codec/src/seeds.rs:1474-1482`) is "seed {n} matches seat
{} when read as {}: rerun with `--seed-language {n}={} --accept-seed-language {n}`".
The spec's bracket shows "<seed n matches seat i when read as L>", so a
port would leave out the rerun command.
(b) The spec says that `export` and `member --for-spend` "warn with it,
add "; this run reads …"". Here "it" is the quoted text, with its
"; read in English, …" tail and the bracket. The build warns
`format!("{}; this run reads seed {} as {} (its seat is filled and
scanned so)", m.hint(), …)` (`seat.rs:291-296`). That is the short
hint, with no English tail and no "also" bracket. When two lists match,
or the other reading is another given seed, it warns `m.hint()` once
for each match (`seat.rs:280-290`).
Fix: write the bracket as "[; it also matches: <the hint, for each
other match, "seed <n> matches seat <i> when read as <Language>: rerun
with `…`">; …; name the list the plate was made in]", printed by the
read verbs when other lists match. Then write: "`export` and `member
--for-spend` warn with the hint's first clause alone ("seed <n> matches
seat <i> when read as <Language>: rerun with `--seed-language
<n>=<language> --accept-seed-language <n>`"), adding "; this run reads
…" when they read the seed so, and print that clause once for each
match when they only warn".

**M-2 (11640, 10810-10811, 10961, 11627-11628; residual of r101 M-3):
migrate-on-spend is still unconditional in three places.**
- 11640 still says that the heir line is "additive to §7a's advice
  printed on every run".
- §7 `create`'s output list (10810-10811, "and the **migrate-on-spend**
  advice") and its closing-checklist order (10961, "§7a's
  migrate-on-spend text") have no epoch-axis condition, although the
  build adds the line only `if ev.axis().has_axis()`
  (`crates/mr-cli/src/create.rs:2641-2644`).
- At 11627-11628, the heir line comes "one line after it". On an
  epoch-less card with the heir's shape, the build prints `HEIR_SWEEP`
  with no advice before it (`member.rs:504-509`), so "after it" has no
  referent there.

Fix: at 11640, write "additive to §7a's advice"; at 10810 and 10961,
add "(not on an epoch-less card, §6)"; at 11628, write "one line after
it (alone on an epoch-less card)".

**M-3 (11123-11126): the scope of the re-mint exception is "every key
given", but the build tests every seat's cold input.** The condition is
`cold_inputs.iter().all(|k| k.as_ref().is_some_and(|k| k.is_plate() &&
k.fingerprint.is_some()))` (`crates/mr-cli/src/create.rs:2398-2402`).
`cold_inputs` has one entry per seat, from `uprun::seat_keys`
(`create.rs:1572-1584`). A seat the md1 keys is a record there (E53
Minors fold r2 M-1: "an md1-keyed seat is `Some` (a record)"), so it
proves no plate, and `REMINT` is printed. Suppose an `upgrade` gives
mk1 plates with fingerprints for the seats the md1 does not key, while
the md1 keys the rest. A port that reads "every key given" would print
`REMINT_KEYED`, but the build prints `REMINT`. Fix: "except when every
seat's key is a given mk1 plate that carries its fingerprint (a record,
an md1-keyed seat's key included, proves no plate, and a hot seat,
whose key is derived, counts as no plate)".

**M-4 (10766): the long `--slots` item of the re-mint note is cut
short.** The spec quotes "the `--slots` file of its N rows". The build
prints "the `--slots` file of its {} rows, as it was given to `create`"
(`crates/mr-codec/src/kits.rs:1636-1639`). A port would leave out the
clause. Fix: quote "the `--slots` file of its N rows, as it was given
to `create`".

**M-5 (5223-5226): the M-f refusal has another form when several seats
share the path.** The spec says that the refusal names "both
fingerprints and, for a plate, the re-mint line (for a record, the
record to give)". That is the form for one seat at the path
(`crates/mr-codec/src/plates.rs:975-993`). When several seats share the
path, the build names the key's fingerprint and every seat's declared
one, and gives no re-mint or record remedy: "{key} carries fingerprint
{kf}, which no seat at {p} declares (@0 f0, @1 f1): a plate of another
card, or minted with a mistyped fingerprint" (`plates.rs:994-1004`).
Fix: add "; where several seats share the path, it names the
fingerprint each declares and offers no remedy".

## Nit

**n1 (5219):** "(*default*, E53 batch N1 M-e, M-f, choice 2)" reads as
if choice 2 covers M-f. Batch N1 choice 2 is M-e's alone (errata E53
"batch N1: choices for the owner", item 2). Write "M-e (choice 2),
M-f".

**n2 (13499):** "no repository link, owner's ruling" credits a ruling
that none of the fold's sources records. The build notes say only "no
repo link". Cite the message that holds the ruling, or write "no
repository link" alone.

**n3 (3369):** the status entry still lists "the role remedies" among
"Message changes the spec quotes nowhere". The §7 rule now quotes their
grammar, "`--role NAME=ROLE[:LETTERS]`" (9935-9936). Drop "the role
remedies" from that list, or write "the role remedies' `NAME=heir:X`
form".

**n4 (10674, 9939):** in "`--first-hot-child L` needs `--hot-child
L:WORDS` (WORDS: 12 or 24)", L is the letter `mr` fills in
(`hotrun.rs:209`, `{l}`). Next to the capital WORDS, it reads as
another placeholder for the reader. Under the rule's own convention,
write `<L>`: "`--first-hot-child <L>` needs `--hot-child <L>:WORDS`
(WORDS: 12 or 24)". Write the same at 9939.

**n5 (3579-3584):** "unless given `--accept-seed-language <n>` for that
seed (except the recovery reading …, which prints this warning and
needs no flag, …) (one flag per seed, …)" puts two parentheticals side
by side. Its "this warning" also points forward, to the text quoted
after "with it prints:". Write "… for that seed (one flag per seed,
…), and with it prints: "…" The recovery reading of a `0x00` plate
under the language hint above prints the same warning and needs no
flag (E53 R3-7, batch I-b choice 5)."
