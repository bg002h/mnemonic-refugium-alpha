# Whole-diff review r8: M13a (`mr create`), r7 fold (label bound, range text)

Reviewer: independent adversarial review (Claude Opus 5.5), 2026-09-30.
Branch `claude/project-thread-o0042a`, HEAD `5facbea`. Scope: `git diff f93218f..5facbea`
(`d672761` RED, `5e38015` GREEN, `5facbea` docs) and the toolkit manual commit `b9579cf`
(`docs/manual/src/40-cli-reference/45-mr.md`). Prior review: `whole-diff-mr-M13a-r7.md`
(GREEN; r7-m-1 .. r7-m-3, r7-n-1 .. r7-n-3).

Method: read the whole diff, E47 as amended, the TRACE and FOLLOWUPS additions and the manual
diff. Throwaway integration probes (deleted; tree clean) ran the HEAD binary: about 35 `--role`
names (accents, CJK, Hangul, NFD, digits, underscores, glued phrases in six languages), 23
device names on stdin, and `--time` values typed `+0`, `-0`, `4294967296`, 23-digit and 41-digit
numbers, `1e10`, `0x10`, Arabic-Indic digits.

## Verdict

**GREEN**: 0 Critical, 0 Important, 1 Minor, 1 Nit.

All six r7 findings are fixed, each with a row that fails without the fix. No secret and no
refused name reached any stream in any probe. The one Minor is that the new "at most 5 words"
bound has a hole for glued runs, which the docs mention but understate.

## Critical

None.

## Important

None.

## Minor

### r8-m-1: a glued run with one stray or mistyped character shows up to about 10 words (a whole phrase of 3-letter words), so "a taken label shows at most 5 words" is false for it

Locations: `crates/mr-cli/src/common.rs:815-832` (`label_secret`: a token counts as `run_together(t).unwrap_or(1)`,
so one stray character makes a token 1 word); the claims at `common.rs` doc ("So a label that
is taken shows at most 5 words of a phrase"), `design/SPEC_ERRATA_mr_v0_1.md` (E47, "at most 5
words of a phrase"; the parenthetical says the bound "for it is the 40 characters"),
`design/FOLLOWUPS.md` `mr-spec-errata-e47` ("so a taken label shows at most 5 words of a phrase"),
and the manual (`45-mr.md`).

Probes on HEAD, `--role <name>=creator:A`, exit 0, the name printed on the kits (English test
words, 3 and 4 letters):
- `campcalmageawaycake1crewsizehandfeelface`: 10 words glued, one digit inside; taken.
- `campcalmageawaycakecrewsizehandfeelfaceh`: 9 words + a trailing letter; taken.
- Spanish, 8 words of a phrase glued and cut at 40 characters (last word partial), NFD accents:
  taken. The same for French.
Without the stray character the same runs are refused (`...faceh` minus `h` is 39 chars, 10
words: refused). Hangul, Japanese and Chinese glued runs of 6 to 8 words were refused in every
form tried (glued, or spaced with U+3000).

Scenario: a user who pastes a phrase as a name, trimmed to 40 characters or with a stray
character, gets it printed on every kit and in the participant refusal line. With 10 words known
of 12, what remains is 2 words: 22 bits, about 2^18 after the checksum, so the seed is in effect
shown. Twelve 3-letter words fit in 36 characters, so a whole phrase can pass. The E47 text
states the exception ("for it the bound is the 40 characters") but presents it as a footnote
under a 2^73 figure; 40 characters bound nothing useful here. The user has to type the phrase
as a name themselves, so I rate it Minor, as r7-m-1 was; the wording is what must change.

Fix, either:
- (a) close it: count a token that `run_together` cannot split by its longest segmentation with
  skips (or, cheaply, refuse any single token over 12 characters, where the longest BIP-39 word
  is 8; `coldcard-mk4-basement` has tokens of at most 8). Add the first probe as a row beside
  `m13a_fold_r7_label_bound_counts_glued_words`.
- (b) restate it in all four places: "a glued run with a stray character among it counts as one
  word: up to 13 words of 3 letters fit in 40 characters, so it can show a whole phrase"; drop
  the sentence "a taken label shows at most 5 words" or qualify it "of separated words".

## Nit

### r8-n-1: the FOLLOWUPS r7 sentence and the `label_secret` doc comment state the 5-word bound without the glued exception E47 and the manual carry

`design/FOLLOWUPS.md` (`mr-spec-errata-e47`, r7 sentence) and the doc comment of
`label_secret` say "a taken label shows at most 5 words of a phrase" with no exception, while E47
and the manual add the glued-run parenthetical. Make the four texts say the same thing (folds
into r8-m-1's fix).

## Checks of the r7 findings

| Finding | Status | Evidence |
|---|---|---|
| r7-m-1 (residual misstated; 11-word label passes) | fixed for separated words | Both r7 probes refused ("too long (not echoed)"). Structural bound, 5 words and 40 characters, key-shaped names still refused by kind (`m13a_fold_r7_label_key_shaped_refused`). Refusals never echo the name (probes; the rows assert no token of the name, never "seed words"). Hole for glued runs: r8-m-1. |
| r7-m-2 (long descriptive names refused as "seed words") | fixed | The reason now says "too long ... at most 5 words and 40 characters"; a `--role` name is refused before any stdin question; a device name is checked as read (its questions repeat, stated in E47 and the manual). |
| r7-m-3 (TRACE name not runnable) | fixed | The test is at the crate root of `main.rs`; `m13a_fold_r6_role_why_matches_library` matches by bare exact name (M13a 275/275 live). |
| r7-n-1 (range text echoed `+`/zero-padded values) | fixed | `value_reason` drops any head of `-`, `+`, digits before " is not in "; the fixed message keeps its digits ("not in 0 … 4,294,967,295": built from the range, not stripped). Probes: `+4294967296`, `04294967296`, a 41-digit value ("number too large", no echo). `m13a_fold_r7_not_echoed_signed_padded` fails on the old code, which stripped only the exact typed prefix. |
| r7-n-2, r7-n-3 | docs/rows | The FOLLOWUPS "two more" now reads "three more" for its three listed values. TRACE arithmetic 270 + 6 - 1 = 275 is correct. |

Realistic names accepted (probes): as `--role` names `Ñandú-2`, `北京办公室`, `田中さんのiPhone`,
`cold_storage_2024`, `サムスンギャラクシー`, `김민준의폰`, `a-b-c-d-e`, NFD `José-Müller`; as device names
`Ledger Nano S Plus`, `Trezor Model T`, `Papa's Trezor Model T`, `Zoë's Pixel 7`, `Åsa's phone`,
`Jean-Luc's iPhone`, `Müller Familie Tresor`, `Sarah O'Brien 2`, `Mama Rosa's tablet`,
`Dr. Hans-Peter M.`, `Nguyễn Văn An`, `Đặng Thị Hoa`, `Ledger Nano X (work) 2`,
`Samsung Galaxy S21 Ultra`. Refused as expected: `a-b-c-d-e-f`, `a.b.c.d.e.f`, 41 characters,
6-word device names such as `Coldcard Mk4 in the basement safe`, an 8-word phrase, `zoo` x 6.
(A `--role` name with a space is refused by the library grammar, not this bound: pre-existing.)

Arithmetic: 12 words are 132 bits (128 + 4 checksum). Five known words are 55 bits, leaving
7 x 11 = 77 bits, of which 4 are fixed by the checksum: 2^73. Correct, for 5 separated words.

## Gates

Captures under `/home/claude/scratch-m13a-r8/`.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0; 77 `test result: ok` lines, 0 failed |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| TRACE rows by bare exact name (`cargo test --locked --workspace -- --exact <names>`, one run) | exit 0, 0 failed. M13a **275/275** live (7 retired names unmatched, as TRACE records them), M12 **139/139**, M11 **226/226** (the retired `m11_member_forspend_network_warn` unmatched) |
