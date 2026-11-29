# REVIEW-mr1-r208: re-check of the r207 fold (5df079cd, after 6980eaaf)

Scope: `git diff 6980eaaf 5df079cd -- design/SPEC_refugium_mr1.md` (89
insertions, 48 deletions), the status entry "Build readings of PRs 45
and 47, Q1 to Q19" with its Build impact (L5225-5375), §7 `verify`
(L16020-16090), the checklist gloss (L15240-15246), the per-seed
checklist line (L13035-13042), §9 Q44 (L19070-19082) and the §7
usage-error list (L13755).

Counts: 0 / 0 / 3 / 4

No Critical and no Important finding.

## r207 findings

| r207 | Fold | Verdict |
|---|---|---|
| M-1 | Step (1) (L16081-16084), lead, status entry and Build impact: "the prompt's two answers, or a `--passphrase` value and one answer on stdin, never a third" | Fixed. Build impact's test list lacks the prompt-route case (N-2 below) |
| M-2 | Prompt reads stdin before step (1) and before step (3), pipe read as it is, empty answer refused by the mismatch text, end of input refused with a text; test list reworded | Fixed in part: ordering against the earlier refusals and end of input after a first answer are open (M-2, M-3 below) |
| M-3 | Differing-answers text and its reason, named in the test | Fixed |
| M-4 | "and type it again if `mr` asks" restored in the gloss (L15243) and the status entry | Fixed |
| N-1 | Reason for "twice" added to both *default* clauses | Fixed |
| N-2 | Per-seed checklist line says "card form" (L13037-13039) | Fixed in prose, but the printed text changed with no Build impact (M-1 below) |
| N-3 | "before any prompt" in §7, status entry, Build impact and tests | Fixed |
| N-4 | Q44 names the parentage form's seed L exception and the usage error | Fixed. §7 L13755 does list `--passphrase` |

Lost text: none. Every removed clause is present, reflowed or
reworded ("a second time" became "once more", with the same meaning).

Style: every added line is at most 74 characters (counted in
characters with Python). No gendered pronoun in any added line. Quotes
and backticks balance in each changed paragraph (the per-line odd
counts are multi-line quotations that close in later lines). No added
blockquote line starts with a list marker. PASSPHRASE, SEEDS_YOU_HOLD
and SIBLING_CARDS are in capitals. "No wire change." is kept (L5376).

## Minor

**M-1. The per-seed checklist line's printed text changed, but the
status entry's Build impact does not list it (L13037-13039; L5269-5271;
L5359-5361).**
The quoted text now reads "which `mr verify`'s card form cannot take
yet". The build prints "which `mr verify` cannot take yet". Build
impact says "(2) to (17): no behaviour change", and no item or test
names this line. The status entry says only that the line "say[s] that
only `mr verify`'s card form takes no passphrase", without calling it an
erratum.
Fix: in the status entry after "(review r207 N-2, N-4)" add "(an
erratum to the printed text)", and in Build impact (1) add "the
per-seed checklist line's text names `mr verify`'s card form (pinned by
the one test that reads it)". Also add "the checklist line" to the
manual lockstep list (L5371-5374).

**M-2. The prompt's place among the refusals that precede step (1) is
not fixed (L16044-16045; L16063-16073; L5240-5241).**
The prompt "reads stdin ... before step (1)". But `--against`'s member
(0, 0) check, the no-child-entry refusal and a `--passphrase` for
another seed all run "before step (1)" too, and only the last says
"before any prompt". Step (1) then refuses seed L missing or given
twice, and a mismatch. A creator can type a passphrase twice and then be
told that seed L was not given, and a pipe consumes two lines first.
Fix (§7 `verify` and the status entry): "the prompt runs after every
refusal above that comes before step (1), and after step (1)'s seed L
check (none or two), so a refusal that needs no answer is not preceded
by one" and in Build impact (1) "the prompt after those refusals". If
the intent is a prompt before all of them, say so and give the reason.

**M-3. End of input after a first prompt answer is not covered
(L16050-16053; L5242-5245; L5346-5348).**
"End of input is refused, 'seed <L>'s passphrase was asked for on
stdin, and none was given'". If the first answer arrives and the input
ends before the second, the second answer is either "none given" (this
text) or an empty answer (the differing-answers text, if the first was
not empty). The text and the tests pin only "end of input at the
prompt".
Fix: "end of input at either answer is refused with this text, an empty
answer being a line with nothing on it" and a test "end of input after
the first answer".

## Nit

**N-1. Two new *default* or unmarked rules give no reason (L16050-16053;
L5242-5245; L16072-16073).**
"(*default*, review r207 M-2)" cites the review but states no reason.
Fix: add "(a pipe is read as `create` reads one, so a script feeds the
same lines in the same order; an empty answer is a passphrase of none,
not a missing one)". The same applies to "before any prompt" (reason: a
refusal that needs no answer must not follow one).

**N-2. No test pins "never a third" on the prompt route (L5349-5351).**
The test is "a no-seat parent asked once more after `--passphrase` and
never a third time". The prompt route, where the second answer serves,
is the case a build that reuses `hotrun.rs`'s no-seat check would get
wrong.
Fix: add "a no-seat parent given by the prompt asked exactly twice".

**N-3. Two stale sentences still say `mr verify` takes no passphrase
(L9386-9387; L9249-9250).**
L9386 "While `mr verify` takes no passphrase (§6 'Unengraved sets')" and
L9249 "`mr` takes no passphrase until the build's `--passphrase` lands"
are true of the card form only, as r207 N-2 found for L13037.
Fix: "While `mr verify`'s card form takes no passphrase" and, at L9249,
"`mr`'s read verbs take no passphrase".

**N-4. §5c L11759-11761 says "asked a second time on stdin", §7 says
"once more" (L16081-16084).**
The two agree in meaning, but §5c omits that the prompt's second answer
serves, which is the point of M-1 in r207.
Fix (§5c): "a parent that fills no seat then asked a second time on stdin
as `create` asks it, the prompt's second answer serving (§7 `verify`)".
