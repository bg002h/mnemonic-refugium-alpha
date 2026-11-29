# REVIEW mr1 r181: build-texts reflow; md-codec dependencies current

C / I / M / N = 0 / 0 / 2 / 2

## Scope

`git diff HEAD~1 -- design/SPEC_refugium_mr1.md` at 9884b9d (branch
`claude/project-thread-4ymwbf`): (1) the reflow of the status entry's
build-texts paragraph (~L4445), §7's re-mint note (~L13366) and §7
`export`'s spend-line header (~L15313); (2) item (3) of the status entry
and its edits at §3 ~L5473, §4 ~L6272, §7 ~L12711, §9 Q17 ~L16750 and
§9 Mandatory follow-ups ~L17257. Checked against descriptor-mnemonic
`origin/main` (md-codec 0.48.4, tag `md-codec-v0.48.4`, commit
3e898ae): `design/FOLLOWUPS.md` entries `refugium-q17-unadmitted-split`
(resolved, md-codec 0.48.4) and `refugium-liana-key-per-member`
(wont-fix), `chunk.rs`, `encode.rs`, `codex32.rs`, `lib.rs`,
`to_miniscript.rs`; and the build tree (`mr-codec/src/card.rs` already
calls `md_codec::chunk::split_unadmitted`).

Verified clean:

- Reflow: `--word-diff=porcelain` shows no word change in the
  re-mint-note and spend-line hunks; in the status entry the only word
  changes are the new title, item (3) and the build-impact tail.
- `chunk::split_unadmitted` exists (`chunk.rs:275`, re-exported in
  `lib.rs:55`), shipped in 0.48.4; `encode_payload_unadmitted`
  (`encode.rs:207`) and `codex32::wrap_payload` (`codex32.rs:82`, `pub
  mod codex32`) predate it, as the spec says.
- `build_liana_internal_key` (`to_miniscript.rs:521-529`) documents
  "ALWAYS the `<0;1>` derivation" per md-codec's SPEC §2 step 6; the
  FOLLOWUPS status is wont-fix, `mr` deriving per-member keys itself.
- No remaining text calls either item pending ("to implement",
  "follow-up for md", "until ... is fixed" all gone; L11599's
  "follow-up for md" is an unrelated hint). Build impact "none" holds:
  the build already uses `split_unadmitted`.
- Added lines all ≤ 74 chars; no gendered pronouns; backticks, quotes
  and parentheses balance in every changed hunk.

## Findings

### M1. Mandatory follow-ups dates both counterparts to 0.48.4 (L17258)

"The unadmitted counterparts of `encode_md1_string` and `chunk::split`
(Q17) shipped in md-codec 0.48.4 (`chunk::split_unadmitted`)" says
both shipped in 0.48.4. Only the chunked one did; md-codec has no
named `encode_md1_string` counterpart, and the single-string form
(`wrap_payload` over `encode_payload_unadmitted`) predates 0.48.4 (the
FOLLOWUPS entry and commit 3e898ae both say "already existed"). §3 and
Q17 state this correctly, so this item disagrees with them.
Fix: "The unadmitted counterpart of `chunk::split` (Q17) shipped in
md-codec 0.48.4 as `chunk::split_unadmitted`; the single-string form
was already `codex32::wrap_payload` over `encode_payload_unadmitted`."

### M2. §4 keeps the "defect" framing beside "by its own spec" (L6269)

The kept text says md-codec "cannot be reused as-is" because
`build_liana_internal_key` "hard-codes the child numbers 0 and 1, so
for any member other than (0, 0) it would silently emit member (0, 0)'s
internal key". Beside the new "md-codec keeps `<0;1>` by its own spec"
this reads as a bug md declined to fix. It is also not exact: the
function is private (`fn`, `to_miniscript.rs:529`), so `mr` cannot call
it, and given a chain c ≥ 2 it returns `Error::ChainIndexOutOfRange`
rather than emitting anything. The sentence also says `mr` derives the
keys "itself" twice.
Fix: "md-codec's `build_liana_internal_key` (`to_miniscript.rs`)
derives at `<0;1>` by md-codec's own spec, so md-codec renders member
(0, 0)'s internal key for every member; `mr` takes the xpub from
`liana_unspendable_xpub` and derives `/c/*` and `/c+1/*` itself
(wont-fix in md-codec: descriptor-mnemonic `design/FOLLOWUPS.md`
`refugium-liana-key-per-member`)."

### N1. Call-shaped notation does not type-check (L5475)

`codex32::wrap_payload(encode_payload_unadmitted(d))`: `wrap_payload`
takes `(&[u8], usize)` and `encode_payload_unadmitted` returns
`Result<(Vec<u8>, usize), Error>`. It is md-codec's own shorthand
(FOLLOWUPS, commit message), so harmless; Q17's prose form
"`codex32::wrap_payload` over `encode_payload_unadmitted`" is exact.
Fix (optional): use the prose form here too.

### N2. §3's "Which form" can now name the function (L5459-5467)

"md-codec's chunk layout over the unadmitted bytes when chunked" and
"md1's chunk layout as md-codec's `split` writes it ... over the
unadmitted bytes" describe exactly `chunk::split_unadmitted`, which
the next paragraph now names. Fix (optional): "`chunk::split_unadmitted`
(md-codec's `split` layout over the unadmitted bytes) when chunked".
L1233 is a dated build-impact record; leave it.
