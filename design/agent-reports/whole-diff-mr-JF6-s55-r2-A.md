C=0 I=0 M=1 N=2

The fold is correct and nothing blocks the merge. One Minor (not new in this fold) and two Nits.

## Critical
None.

## Important
None.

## Minor
**M-1. A `--card` / `--sibling` / `--bundle-card` value typed in groups with spaces is refused as "groups split by the shell", so it never gets the count. The manual now says it does.**
- **Where:**
  - `crates/mr-cli/src/export.rs:738`: `v.split_whitespace().map(str::to_owned).collect()`
  - `crates/mr-cli/src/create/sibling.rs:488`, `read_one`: the same `text.split_whitespace()`
- **What happens:** both split the value into single groups before `read_card` / `read_card_any_network` sees it. `card_strings` then has nothing to rejoin, and `check_not_split` returns `GroupsSplit`.
- **Reproduced at fc9647d** (positional card good, `--card` typed in groups of 4 with spaces):
  - The good card is refused: `mr: card 2: the arguments after `mr1` look like the groups of one mr1 string that the shell split at its spaces: quote the whole string ('mr1… … …') or give it without spaces`.
  - The card with a character dropped gets the same refusal, with no "the string has N characters".
  - The advice is wrong as well: the user did quote the string.
  - The hyphen-grouped `--card` works and counts 90 correctly.
- **Why it matters here:** the manual's new Checksums sentence (toolkit 44693c6, `45-mr.md` Checksums row) says "a string typed in groups of 4 gets the same count as one typed whole". That is false for these three flags.
- **Fix:** pass the flag value whole, e.g. `vec![v.to_owned()]`. `read_card_any_network` → `card_strings` already splits before each `mr1` piece and keeps the groups, exactly as for the positional card. Add a row: `export --card` with one string in space-separated groups counts the same as typed whole. If you'd rather not change behaviour now, narrow the manual sentence and file a FOLLOWUP.

## Nit
- **N-1.** `design/SPEC_ERRATA_mr_v0_1.md`, E56 "Review r1 fold", I-1 bullet: the list of verbs sharing the count (`decode`, `verify`, `units`, `member`, `address`, `export`, `upgrade`) leaves out `current` and `create --sibling`/`--bundle-card`. Both go through `read_card` / `read_card_any_network`, and `current` printed the correct count in my probe (88).
- **N-2.** `crates/mr-cli/src/export.rs:754`: `check_tlv_handout(&card, …)?` runs inside the same per-card loop but outside the new `map_err`. On a run with several cards, that refusal doesn't name which card it is about. It is outside B M-2's "card that cannot be read", so it is optional; it could take the same "card {n}: " prefix.

## Verified
- **I-1 count, on the binary rebuilt just before each probe** (m8 chunked vector, 4 chunks of 91; also a single string):
  - Dropped and added characters give the right count and that chunk's own index: chunk 2 with one dropped is "string 2 … 90"; chunk 1 with one added is "string 1 … 92"; chunk 3 with one dropped is "string 3 … 88".
  - These typings all give the same count:
    - groups with spaces (quoted)
    - groups with hyphens
    - mixed hyphens and spaces
    - upper case
    - the whole chunked card as one quoted value in groups (`card_strings` split)
  - Verbs checked: `decode`, `verify`, `units`, `member`, `address`, `current`, `export` (positional and `--card` with hyphens), and `repair`'s uncorrectable refusal (one value per chunk, and one quoted value).
  - Unquoted groups are refused earlier as `GroupsSplit` (no count), as designed.
  - `strip_separators` drops only whitespace and `-`, the same set `codex32::parse` drops, so the count is exactly the characters the codeword reads, `mr1` included. `InString.index` is the caller's order (`check_set`, `repair`), and `refused_length` indexes the same post-`card_strings` vector.
  - `create --sibling` was not run end to end (it needs the full create arguments). By code it reads through `read_one` and has the same issue as M-1.
- **B M-2 prefix:**
  - positional card bad with `--card` present: "card 1: string 2: …"
  - bad `--card`: "card 2: …"
  - three cards, the third bad: "card 3: …"
  - single-card run: no prefix
  - No double prefix: `read_card` messages never start with "card <n>", and the other "card N" lines are separate messages.
- **RED-ness:** worktree at 54b05b7 with fc9647d's `mr-cli/tests/jf6_items.rs`, own target dir under `/home/claude`, now removed. All 4 rows fail for their own reason:

  | Row | Count at 54b05b7 | Expected |
  |---|---|---|
  | `jf6_s55_i1_grouped_chunk_counts_its_characters_only` | 104 | 84 |
  | `jf6_s55_i1_grouped_single_string_counts_its_characters_only` | 85 | 69 |
  | `jf6_s55_i1_units_counts_the_oh_cards_characters_only` | 85 | 69 |

  `jf6_s55_r1_b_m2_export_card_refusal_names_the_card` failed because the refusal named no card. These match the TRACE prose.
- **TRACE, errata, FOLLOWUPS:**
  - All 14 TRACE row names match exactly one test fn each (10 CLI, 4 library).
  - A script check of the counts table: every row's columns sum to its Rows, and the columns sum to the Total 2,326 (99/727/125/521/226/213/415).
  - The E56 "Review r1 fold" text is accurate apart from N-1, and its spec-thread item is well founded (spec L7920 "the count as typed").
  - FOLLOWUPS entries `mr-card-length-in-codec-vectors` and `mr-over-93-refusal-names-no-count` are both present and well formed.
- **Manual (toolkit 44693c6):**
  - The text matches the binary: Checksums row, `repair` paragraph, the lead's one-key and binding sentences, the `upgrade` example (78, pinned by its row), and the `--card` row ("card 2: the mr1 checksum does not verify …").
  - No double-backtick span added by the fold ends in a backtick. The older spans ending in a backtick and then a space are the padded form and valid.
- **Rules:**
  - The fold's added code has no m13a-banned tokens, no `print!`/`dbg!`, and no heredoc or `$()` in printed commands.
  - No secrets are echoed.
  - The fold's tests split no lines without first doing `.replace("\r\n","\n")`.
- **Gates at fc9647d:**
  - `cargo test --locked -p mr-cli --test jf6_items`: 169 passed, 0 failed.
  - `cargo clippy --locked --all-targets -- -D warnings`: clean (exit 0).
- **Clean-up:** probe files and the worktree are removed. The checkout is unchanged: only the four pre-existing untracked agent reports.
