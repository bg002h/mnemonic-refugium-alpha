C=0 I=1 M=2 N=2

## Critical
None.

## Important
**I-1. The length in both refusals counts display separators, so the printed <N> is wrong for any string typed in groups.** `crates/mr-cli/src/common.rs` `refused_length` (~L216) counts `strings.get(index).map(|s| s.trim().chars().count())`. The string layer drops whitespace and `-` before any check (`mr_codec::codex32::strip_separators`, codex32.rs L48-51, as the module doc says). The kit's `card length` counts the string without them.
- Reproduced at head with the 70-character oh card (`m13a_fold_r5__oh_create`): I dropped one character and typed the rest in groups of 4 (`"mr1z p97g 65xy …"`).
  - `decode`, `verify` and `units` all say "the string has **86** characters, `mr1` included: … compare them with 86, and with the card length …". The kit line says 70 and the engraving has 69.
  - The same string typed with `-` separators: 86.
  - `repair` of it: "string 0: … the string has 86 characters, `mr1` included: compare them with …".
- So someone who types the card as engraved in groups is told to count 86. That is 16 off the kit's 70, and the engraving can never match it. This is the user the pointer exists for, and it now says "compare them with <N>", so they compare against a wrong number.
- How old it is: the counting predates this PR (E56 choice 46). PR 55 makes <N> the comparison target, and the repair route that copies it is new.
- Fix: count `mr_codec::codex32::strip_separators(s).chars().count()` (the canonical form, the way `canonical_card_strings` builds it). Add a RED row that types a dropped-character string in groups, for both `decode` and `repair`.
- The spec's "the count as typed" (§3 *Card length*) could be read as counting separators. I'd ask the spec to say "separators not counted". The rule says <N> is "characters, `mr1` included", compared with the kit's length, so the build should count the way the kit does.

## Minor
**M-1. An added character in a full-length string gets no length pointer, and its count uses other units (spec gap, probably a follow-up).**
- Every full chunk of a big card is 96 characters ("60 of 96", the stress snapshot), and a one-string card can be 96 too. One extra character there trips the over-93 check before the checksum.
- Verified on chunk 5 of the stress card:
  - `decode`: "string 5 (strings count from 0, as in `mr repair`): the string has 94 symbols after mr1; the regular code allows at most 93 (80 data plus 13 checksum)".
  - `repair`: the same text.
- There is no pointer to the kit line, and the count is in "symbols after mr1" (94) where the kit says "96 characters, `mr1` included". A user compares 94 with 96 and suspects two missing characters.
- The spec only puts the pointer on the checksum and uncorrectable refusals, so the build matches the spec. Suggested follow-up: give this refusal the same "<N> characters, `mr1` included" plus the pointer, or file it in FOLLOWUPS.

**M-2. `export --card` refusals don't say which card failed** (`export.rs` ~L740, which calls `read_card` per card, older than this PR). I typed a good main card plus `--card <dropped-char string>`. The refusal is the bare checksum text with "the string has 69 characters", with no "card 2". In a bundle run the user can't tell which engraving to count; a chunked `--card`'s "string <i>" has the same problem. Fix: prefix "card <n>: " the way export's other card-level messages do. This is next to my area.

## Nit
**N-1.** A one-string card's checksum refusal has no "string 0:" prefix, while `repair`'s refusal of the same string does ("string 0: more than 4 …"). This is consistent with the spec, which only puts "string <i>" on chunked output, so it's only an observation.

**N-2. The shared `target/debug/mr` changes under you.**
- At about 03:35 a rebuild by another process left a `target/debug/mr` that printed the bare "the card header ends inside its purpose number field" with no re-mint sentence. Shortly after, the binary was deleted outright.
- My own `cargo build --locked -q -p mr-cli` at head 54b05b7 gives the correct text.
- Other reviewers' probes against `target/debug/mr` may have hit the stale binary. Anyone who saw the bare text should rebuild and re-probe before reporting it as a defect.

## Verified
All checks ran at head 54b05b7, on a binary I built myself and copied to my scratchpad.

**Item (c), the checksum pointer** (common.rs L240-249). The text matches spec §3 *Card length* byte for byte: "…compare them with <N>, and with the card length on your kit notes' digest line, where it has one (the `card length` line `mr create` or `mr upgrade` printed)".
- Single string, character dropped (69) and added (71): `decode`, `verify` and `units` show the right count, `mr1` included.
- Chunked stress card, character dropped in chunk 5: "string 5 (strings count from 0, as in `mr repair`): … has 95 characters …". That is the right chunk's own length, and "string <i>" is the typed index.
- Upper-case input counts correctly.
- Every verb that reads a card goes through `read_card` or `read_card_any_network`, so all of them carry the pointer: decode, verify, units, member, address, current, export (first card and `--card`), and create/upgrade `--sibling`/`--bundle-card` mr1 values (sibling.rs L508 keeps the message under its label). The only other `decode_strings` callers are create.rs (cards it builds itself) and repair's post-check.

**`repair`'s uncorrectable refusal** (repair.rs L23-39). The text matches spec §3 `repair`: "; the string has <N> characters, `mr1` included: compare them with " + pointer. Checked on a one-string card (dropped and added) and on chunk 5 of a chunked set (95). `refused_length` indexes the same post-`card_strings` vector that `repair_card` wraps in `InString`.

**Item (7), the truncated purpose.** `error.rs` `truncated_tail` adds "; " + `PRE_RELEASE_REMINT` only for `PURPOSE_FIELD`. With vector `mr1qp9pq84gkqraumnkl5gzm`, the full sentence prints in:
- decode (testnet and signet), verify, units, member, address, current and export;
- repair with nothing corrected (the warning ends after "(<refusal>)", exit 0);
- repair with one correction (the warning ends with the caveat only, no "check it character by character", exit 5).

The `if truncated` arm is gone and `truncated` still feeds `pre_release`. The vector JSON was regenerated to the full text. The library test covers other fields (horizon) staying unchanged. The re-mint advice matches the other two pre-release forms word for word, and its "or is damaged" hedge is the spec's chosen wording.

**Item (a).** `jf6_r6_9_malformed_hot_family_values_exit_one`, including `--bundle-account C:85:0`, passes with exit 1. So do `jf6_s55_3_repair_of_a_dropped_character_names_the_length` and `jf6_n_j1_n2_dropped_character_names_the_typed_length`. I ran the existing test binary with `--exact`.

**Secrets and shells (E47).** The refusals print only a count and never echo a character of a damaged string. They print no runnable command with heredocs, `$(...)` or `<placeholder>`; repair's `next:` line uses capital placeholders. Nothing mainnet.

**Manual** (toolkit f692e18f).
- The Checksums row's quote matches the binary byte for byte from "; the string has" to "printed)".
- The Network row's added clause ``the card header ends inside its purpose number field; <the same sentence>`` is right.
- The repair paragraph's quote matches the binary; the `card length` code span wraps across a line break, which renders the same.
- The purpose paragraph (~L783) describes the warning's ending correctly.
- None of the new double-backtick spans ends in a backtick. The old ``…`--network main` `` spans in the Network row end in backtick-space; they predate this commit.

My scratchpad probe files are removed.
