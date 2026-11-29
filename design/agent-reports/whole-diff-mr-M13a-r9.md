# Whole-diff review r9: M13a (`mr create`), r8 fold (12-character token cap, `glued_words`)

Reviewer: independent adversarial review (Claude Opus 5.5), 2026-09-30.
Branch `claude/project-thread-o0042a`, HEAD `d1b7070`. Scope: `git diff b65741d..d1b7070`
(`d0a722c` RED, `3761ffa` GREEN, `d1b7070` docs) and toolkit manual commit `82b32e5`
(`docs/manual/src/40-cli-reference/45-mr.md`). Prior review: `whole-diff-mr-M13a-r8.md`
(GREEN; r8-m-1, r8-n-1).

Method: read the diff, E47, the TRACE/FOLLOWUPS additions and the manual diff. Throwaway
integration probes (deleted; tree clean) ran the HEAD binary over about 90 `--role` and device
names (German, Spanish, French, Italian, Portuguese, Czech, Russian, Arabic, Korean, Japanese,
Chinese, English), glued and separated runs of 5 to 8 words in eight lists, typo runs, and
3-letter truncations. To check "fails without the fix", `common.rs` was put back to `b65741d`
and `m13a_fold_r8` run: 4 of 5 rows fail (`bound_kept`, `glued_stray_counts_words`,
`reviewer_probes_refused`, `token_over_twelve_refused`); `realistic_names_kept` is a pin that
passes, as TRACE says. The file was then restored (`git checkout`).

## Verdict

**GREEN**: 0 Critical, 0 Important, 1 Minor, 1 Nit.

r8-m-1 and r8-n-1 are fixed. No secret and no refused name reached any stream in any probe
(refusals never echoed the name; `echo=false` on every refused role and device probe).

## Critical

None.

## Important

None.

## Minor

### r9-m-1: the stated residual ("words typed with a mistake") omits deliberate 3-letter truncations, which pass 12 to a label

Locations: `crates/mr-cli/src/common.rs` `label_secret` doc comment (the "What the bound does not
count are words typed with a mistake" sentence, about lines 848-853), the same sentence in
`design/SPEC_ERRATA_mr_v0_1.md` E47 (about line 2806), `design/FOLLOWUPS.md` `mr-spec-errata-e47`
(r8 sentence) and `45-mr.md` (the paragraph ending "`role carol=helper lists seeds`").

Scenario: a role name `=creator:A` with the name `cresizcupmed-hansoldrihob-twecaufeeans`
(the first 3 letters of 12 public-test English words, in three tokens of 12 characters, 38
characters) exits 0 and is printed on the kits. The same for Spanish and French truncations.
A 3-letter prefix is not a list word and not a 4-letter prefix, so `glued_words` counts none of
them, and the 12-character cap and 40-character cap are both met. A 3-letter prefix leaves about
one or two candidates per word, so the 12 words are shown in effect. The four texts, which are
identical to each other, present the uncounted class as "words typed with a mistake" with one
letter wrong; a truncation is an abbreviation, not a mistake. The user must type the phrase in
as a name themselves, so I rate it Minor, as r7-m-1 and r8-m-1 were; the wording is what must
change. Either restate the residual in the four places ("words typed with a mistake or cut
short below 4 letters") or count a 3-letter prefix of a list word as a word (cost: more false
refusals of ordinary 3-letter tokens, so probably state it).

## Nit

### r9-n-1: ordinary names are refused by the new 12-character cap, with a fixed remedy in the manual only

Locations: `crates/mr-cli/src/common.rs` `LABEL_TOKEN` and its use in `label_secret`.

Scenario: `Kellerschrank`, `Familientresor`, `Steuerberater`, `Werkzeugkasten`,
`Sicherheitsbox`, `Bankschliessfach`, `Schwiegermutter`, `Nachbarschaft` (13 to 16 letters)
are refused as a `--role` name and as a device name ("no word longer than 12 characters"). The
reason names the rule, the refusal is not echoed, and the manual says to write such a word in
two with a separator, so this is by design and the message is actionable; the reason line does
not offer the remedy, only the manual. Same class, from the r7 Han rule and not new: a Chinese
name of 8 characters (`祖母的银行保险箱`) counts 8 words and is refused. Optional: add "(split it
with a separator)" to the reason. Accepted as expected: `safedeposit`, `Schließfach`,
`Tresorraum`, `Rechtsanwalt` (12), `Nachbar-Schrank`, `Grandma's vault`, `Trezor Model T`,
`Coffre-fort Maman`, `Casa de mi abuela`, `Caixa-forte-da-vovó`, `Кладовая-бабушки`,
Korean names of 8 to 10 syllables, `おばあちゃんの金庫`, and 3-token names of 12-letter German
words (`Tresorraum-Rechtsanwalt-Schließfach`).

## Checks of the r8 findings and the brief

| Item | Status | Evidence |
|---|---|---|
| r8-m-1 (glued run with a stray character shows more than 5 words) | fixed | The reviewer's probes are refused (`m13a_fold_r8_label_reviewer_probes_refused`, `_token_over_twelve_refused`, `_glued_stray_counts_words`); at the `b65741d` `common.rs` 4 of 5 r8 rows fail. Probes: 5 words in 8 lists (glued or hyphenated) taken or refused by the length cap, 6 or more always refused; 12 wrong-letter words in tokens of 12 pass, as the residual says. |
| r8-n-1 (four texts differ) | fixed | E47, `45-mr.md`, the FOLLOWUPS r8 sentence and the `label_secret` doc comment carry the same residual sentence. The only difference is in FOLLOWUPS' r7 sentence, which no longer states the bound alone. All four share the r9-m-1 gap. |
| False refusals from `glued_words` skipping characters | none found at 12 characters or fewer | About 60 names with tokens up to 12 characters (German compounds, Grandmother's-Vault, device names, CJK, Cyrillic, Arabic) were taken; every refusal was a token over 12 or a real word count over 5. |
| Echoes | none | Every refused probe: `echo=false`; the r8 rows assert no token of 3 or more characters is shown. |
| Retired row | proper | `m13a_fold_r7_label_bound_counts_glued_words` removed with a comment pointing to `m13a_fold_r8_label_bound_kept`; TRACE says retired and 275 + 5 - 1 = 279, matched below. |
| RED to GREEN probe `act-add` to `zebra-zone` | legitimate | The `role_refused` check "no token of 3 or more characters is shown" hit `act` inside "characters" of the new reason text. The replacement is still 6 words (`ableabout`, `aboveabsent`, `zebra`, `zone` = 2 + 2 + 1 + 1) and still refused by the word count; `act`/`add` remain in the stray-character rows, whose tokens are `actxaddxage`. The probe was changed to fit the harness, not to make the rule pass. |

## Gates

Captures under `/home/claude/scratch-m13a-r9/`.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` (`test.txt`) | exit 0; 78 `test result: ok` lines, 0 failed |
| `cargo fmt --check` (`fmt.txt`) | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` (`clippy.txt`) | exit 0 |
| TRACE rows by bare exact name (`trace.txt`, one run of `cargo test --locked --workspace -- --exact <names>`) | exit 0, 0 failed, 644 `ok` lines. M13a **279** matched, M12 **139**, M11 **226** |
