# REVIEW-mr1-r99: the fold closing §9 Q1 (set-id hash, version field)

Scope: the uncommitted diff to `design/SPEC_refugium_mr1.md` on
`q1-local` (base `acdae71e`), which folds the owner's 2026-10-04
15:11 UTC answer "Keep both" to the two choices left in §9 Q1. The
build values were checked at `claude/project-thread-o0042a` =
`91a1ec2c`.

Critical / Important / Minor / Nit: 0 / 0 / 4 / 5

## Checks that pass

- **Faithful to the build.** `layout.rs` at `91a1ec2`:
  `PROVISIONAL_VERSION_BITS = 3`, `PROVISIONAL_VERSION = 0`,
  `PROVISIONAL_SET_ID_HASH = SetIdHash::PrefixedSha256`,
  `PROVISIONAL_SET_ID_TAG = b"mr1/set"`, `PROVISIONAL_SET_ID_BYTES =
  8`. `identity.rs::set_id` computes
  `sha256_prefix(&[PROVISIONAL_SET_ID_TAG, &pre])`. The engine takes the
  tag bytes and then the preimage, and `sha256_prefix` keeps
  `full[..N]`, the first 8 bytes. That is exactly
  SHA-256("mr1/set" ‖ preimage) cut to its first 8 bytes. The tag is
  prefixed once as plain bytes, so this is not BIP-340's doubled
  SHA-256(tag). `"mr1/set"` is 7 ASCII bytes. `SetId::to_hex` and
  `Display` print 16 lower-case hex digits, which matches "printed as
  16 hex digits" and the 8-hex-digit prefix rule at lines 9657 and
  10585. `91a1ec2` is the tip of the build branch.
- **The w = 3 claim (item 4) is sound.** At w = 3 the values whose top
  three bits are `111` are {7}, 2^(3−3) = 1 value. So reserving 7 alone
  means no single string starts with `111`. Its first symbol, made of
  the 3 version bits and 2 flag bits, is then never index 28 to 31
  (`u a 7 l` in `qpzry9x8gf2tvdw0s3jn54khce6mua7l`). A chunk starts
  `11111`, which is `l`. Both properties hold, and r47 m6's question
  about widths other than 3 falls away correctly.
- **No other part of Q1 is closed by mistake.** Q1 had already pinned
  every other width: horizon 5 + 1, U 5 (normative, `U_ENCODING`
  outside the provisional set), S 5, m 5, the 4-bit letters, the
  32-bit time fields, the bundle list, the rounds field, and flag bits
  0 … 11. Only the hash and the version width/value were left. The plan
  (line 200, "version width and value, U vs U−1") agrees, and U was
  already settled. The "at least 64 bits" rule becomes "64 bits long"
  (4698), which is consistent. The build's `const` assert `>= 64`
  still holds.
- Every live (non-history) "Q1"/"*open*"/"provisional" reference on
  the header or the set-id hash was rewritten: 3855, 4524, 4585, 4604,
  4662, 4669, 4678, 4698, 5814, 13120, 13556. The "provisional"
  mentions left at 4609 and 4637 are about the chunk version 0, which
  is correct.

## Minor

**m1 (3300–3319): the new status entry does not say what it
supersedes.** Earlier dated entries still read as live on this topic:
- 438: "vectors pending Q1"
- 967 (E24): "the hash stays *open* (Q1)"
- 1786 (r47 m6): "left to the owner at §9 Q1"
- 2006 (E38): "at the provisional layout"

The Q42 entry just above follows the convention of naming what it
supersedes ("… are superseded here"). Fix: add one sentence, e.g.
"This supersedes the open or provisional wording on the hash, the
version field and the Q1-pending vectors in the stress-2 I8 (vectors),
E24, r47 m6 and E38 entries."

**m2 (3314–3319): Build impact is incomplete and inaccurate in one
place.**
(a) "(`Question::Q1` retired, as Q11's were)". At `91a1ec2`, Q11's
*constants* lost their `PROVISIONAL_` names, but `Question::Q11` is
still in the enum (layout.rs:33–35, "kept for its open sub-item").
Read as written, the clause claims that Q11's tag was retired, which
is false. Fix: "(`Question::Q1` retired, as Q11's constants were
renamed)".
(b) The entry leaves out these build-side texts that call Q1 open or
provisional:
- the doc comments in `header.rs:29`, `identity.rs:26,65`,
  `card.rs:756`, `corpus_m4.rs:8`, and `layout.rs:110–131,149–157`
  (`RESERVED_VERSION`'s "a Q1 width change moves it")
- the plan's open-questions row (`IMPLEMENTATION_PLAN_mr_v0_1.md:1810`,
  "Q1 … | open")
- the plan's line 956 ("§9 Q1 leaves the wider rule open")

Fix: add "the doc comments and the plan's Q1 row and §-text that call
Q1 open or provisional".

**m3 (3855–3856; Versioning 3935–3982): "v1" against "version 0".**
The spec calls the format "v1" throughout ("a v1 card", "a v1
decoder", "reserved flag set on a v1 card"). Now that the field is
normative, it says this release writes **version 0**. The build has to
warn itself about this ("Field value 0 *is* the spec's format 'v1' …
Do not write 1 here to match the prose", layout.rs:126–131). A port
reading only the spec could write 1. Fix: at 3855, add "(the format
this spec calls v1)" after **version 0**, or add one sentence to
*Versioning*.

**m4 (4524–4527): the vector list reads as already pinned.** The
sentence is now "Vectors on the header layout (closed, §9 Q1): one
valid single-string `mr1` card, a mixed-case string, refused, and an
81-data-symbol string, refused". No strings are given, unlike the
string-layer vectors just before it. The follow-ups (13556) still list
these vectors as to be produced. Fix: "Vectors on the header layout
(closed, §9 Q1), to be pinned (follow-ups): …".

## Nit

**n1 (3297–3298):** two consecutive empty `>` lines come before the
new entry. Every other entry has one. Delete one.

**n2 (4678–4682, 3855–3858):** the reflow leaves short ragged lines:
"`SHA-256("mr1/set" ‖`" alone, and "written and refused (D), since only
a chunk". Reflow both paragraphs to about 72 columns. The widest added
lines (73 bytes, counting `§`/`‖` as multi-byte) are within width.

**n3 (12944):** Q11's closure quotes the owner's words ("Take it").
Q1's has **keep both** in bold lower case. For consistency, write
`(Closed, owner 2026-10-04, "Keep both": the 3-bit version at 0 …)`.

**n4 (12971–12973):** "The build's hash … and its 3-bit version field
at value 0 were provisional, its vectors tagged Q1": the subject is
plural, so it should be "their vectors".

**n5 (13119–13121):** "§5b's size figures are estimates at the build's
header layout, which Q1's closure keeps". The layout is now final, so
"estimates" only needs to describe the rounding, not the layout. A
clearer version: "§5b's size figures use the header layout closed at
Q1".

## Notes, no action

- "Printed as 16 hex digits" (4681) was not on the owner's card, but
  it follows from 64 bits, the build, and the existing 8-hex-digit
  prefix rule. The parenthesis credits the ruling, which is a fair
  reading.
- The history inside the closed Q1 item ("only the hash construction
  and the field widths remain", "at least 64 bits") is kept as record
  and is marked closed at its head. That is acceptable.
