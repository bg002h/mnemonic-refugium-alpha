# Whole-diff adversarial review: M10a stages A and B (seeds, letters, BIP-85, hot seat)

- **Reviewer:** independent adversarial reviewer 1 of 2 (stages A and B; the
  other reviewer covers C and D).
- **Branch:** `m10a-seats`, worktree `/home/claude/wt/mr-m10a`, base `bbb46d5`.
- **Diff reviewed:** `git diff bbb46d5..3b67b83` (A: `dd5f191`/`0eb1992`;
  B: `48e376f`/`3b67b83`). Also reviewed: the docs commit `09da5d0`, and the
  final state of `seeds.rs`, `bip85.rs`, `hot.rs`, `error.rs` and `card.rs`
  (after C and D, `seeds.rs`/`bip85.rs` changed only in rustdoc escapes, and
  `corpus.rs` gained the provisional tags).
- **Inputs:** plan §0 D5/D8, §3 M10, §13; TRACE `m10a_` rows in
  `m10a_seeds.rs`/`m10a_hot.rs`; errata E29; FOLLOWUPS;
  `agent-reports/m10a-external-facts.md`; spec `a3897e5` §1a, §3 (bundle
  decode rules), §5c.

## Verdict

**NOT GREEN: 0 Critical, 1 Important, 7 Minor, 4 Nit.**

The one Important finding is a one-line fix: add a bounded-search precheck in
`bip85::first_free_from_16`. Everything the brief asked to be verified
against external sources checks out. That covers BIP-39, BIP-85, the ten
wordlists, the Trezor and JP vectors, and the 0x02 and accent-less vectors,
all reproduced with my own Python. The word matcher behaves correctly under
adversarial input. The M6 test change is correct.

## Gates

Each gate was run once, with `CARGO_TARGET_DIR=/home/claude/wt/mr-m10a/target-ab`,
inside the worktree. `cargo-nextest` is not installed on this box, so these
are `cargo test` runs.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | 603 passed, 0 failed, 2 ignored (both pre-existing: `flag_coverage_…` goes live in M11, and the M2 exhaustive sweep runs on demand). EXIT 0 |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | clean, EXIT 0 |
| `cargo fmt --all --check` | clean, EXIT 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps` | clean, EXIT 0 |
| `cargo test --locked --doc --workspace` | 1 passed, EXIT 0 |
| `bash ci/repro/vendor-freshness.sh` | OK: md-codec 433 and miniscript 98 files grounded. EXIT 0 |
| TRACE rows by exact name (`--exact`) | `m10a_seeds`: 35/35 passed (TRACE: 35). `m10a_hot`: 24/24 passed (TRACE: 24). The 59 rows match plan §13's stage counts |

Process note: the two reviewers share one session scratchpad, so my first
round of gate logs was overwritten by the other reviewer's. I re-ran
test, clippy and fmt into a private sub-directory; the numbers above come
from that re-run, which I confirmed ran in `target-ab`. `target-ab` and my
probe copy have been deleted.

## External facts, checked independently

The sources were fetched through the proxy from `bitcoin/bips` master,
`trezor/python-mnemonic` master and `bip32JP/bip32JP.github.io`. The SHA-256
of every file matches `m10a-external-facts.md`: the 10 wordlists, BIP-39,
BIP-85, BIP-93, the wordlists note, `vectors.json` and `test_JP_BIP39.json`.

I wrote my own Python oracle, using only `hashlib`, `hmac` and `unicodedata`
plus pure-Python secp256k1 for fingerprints. It uses neither the crate nor
the crate's dependencies. Results:

- **BIP-39.**
  - Checksum: `ENT/32` bits of SHA-256.
  - PBKDF2-HMAC-SHA512 with 2048 rounds.
  - The password is the NFKD sentence; the salt is `"mnemonic"+NFKD(passphrase)`
    (BIP-39 lines 44–56 and 94–96).
  - All 24 Trezor English vectors and all 24 `test_JP_BIP39.json` vectors
    reproduce, entropy → words → seed. The JP vectors use U+3000 and a
    Japanese passphrase.
- **Wordlists.**
  - All ten `bips` lists are already NFKD.
  - The vendored bip39 2.2.2 lists are byte-identical to `bips` master, all
    10 × 2048 words.
  - In each of the six Latin lists there are 0 duplicate stripped words and
    0 duplicate 4-letter stripped prefixes. No 4-letter stripped word is the
    prefix of another word.
  - Simplified and traditional Chinese share **1,275** words, all at identical
    indices.
  - English and French share **100** exact words, none at the same index.
    Their accent-stripped overlap is 123 words.
  - `bip-0039-wordlists.md` (lines 31–33, 49) confirms the Spanish and French
    rules for accent-less and 4-character identification.
- **BIP-85.**
  - The path is `m/83696968'/39'/{lang}'/{words}'/{index}'`.
  - The HMAC key is `"bip-entropy-from-k"` over the 32-byte `k`.
  - Trailing bytes are truncated: 128, 192 or 256 bits (BIP-85 lines 56–60
    and 108–119).
  - The language codes run English 0 … Portuguese 9. This is the same order
    as ms-codec's `MNEM_LANGUAGE_NAMES` and as `SeedLanguage::ALL`.
  - The published 12-, 18- and 24-word vectors (`girl mad pet…`,
    `near account…`, `puppy ocean…`) reproduce in Python and match the
    crate's pinned expectations.
- **The spec's 0x02 vectors**, in `m10a_seeds_vec_0x02_japanese_spanish.json`:
  - I decoded both plates with my own BIP-93 codex32 checker (checksum
    constant `0x10ce0795c2fd1e62a`). They carry payload `02 01 ‖ f585…8f`
    (Japanese) and `02 03 ‖ f585…8f` (Spanish), threshold `0`, id `entr`
    and share `s`.
  - Japanese: seed `909c8c99…2af2`, fingerprint `644acb01`.
  - Spanish: seed `c8797035…d61c`, fingerprint `64b2cbed`.
  - The letter is P for both. Words and seeds are byte-equal to the vector,
    and my fingerprints equal the vector's.
- **The accent-less Spanish vector.** My own matcher expands `ES_TYPED` to
  the canonical `vampiro célula … traje`: every token hits exactly one word.
  It gives the same seed as the plate.
- **The BIP-93 master-seed refusal vector** decodes as threshold 0, id
  `leet`, 32 bytes `ffeedd…00`. That is BIP-93 vector 4, correctly refused
  by name.
- **Hot-seat vectors.** My BIP-85 oracle reproduces them:
  - `A13` 24-word children: K D E J L …, so index 0 is K.
  - `A139`: B then K, so index 1 is K when B is taken.
  - `first_free_from_16` expectations: index 16 is O, 17 is K, 18 is B,
    and 12-word index 17 is N.
- **Seed letter = top 4 bits of the entropy, independent of language.** The
  code computes the letter from `entropy[0] >> 4` everywhere
  (`seeds.rs:541`, `:980`), never from a word. The English block table in
  the vector equals `english.txt[128·L]` … `[128·L+127]` for all 16 letters.

## Word matcher (D8): adversarial probe

I ran these cases in a scratch copy through `read_seeds`. All of them
behaved correctly:

- **Full-width Latin** (`ｖｏｉｄ …`): NFKD folds it, and it reads as English.
- **Upper case and U+3000 separators** in a Latin phrase: accepted, same seed.
- **4-letter prefixes:** accepted.
- **3-letter prefixes:** refused as invalid words.
- **5-letter truncations:** not matched by the prefix rule.
- **Japanese typed in NFC** (precomposed dakuten), separated by U+3000:
  NFKD'd, matched exactly, and read as Japanese.
- **Japanese with one dakuten dropped** (`べんごし` → `へんごし`): refused. The
  CJK lists are exact-match only, as the spec requires.
- **Mixed scripts** (one Japanese word in an English phrase): refused.
- **A Cyrillic homoglyph** (`vоid`): refused.
- **A zero-width space** inside a word: refused.
- **Empty or whitespace-only input:** `SeedWordsInvalid`, no panic.
- **`"ms1"` alone:** `SeedMs1`, no panic.
- **An upper-case ms1 plate:** accepted.
- **A plate with one corrupted symbol:** ms-codec's sanitized text,
  "invalid short checksum (input withheld)". It does not echo the plate.
- **`word1_letter("")` and full-width `ＭＯＯＮ`:** no panic; the second
  resolves to I.

Simplified and traditional Chinese, and English and French when the typed
sentence is one sentence in both lists, go through the "one sentence" path.
The English/French case has one letter subtlety, reported as M-2.

## Findings

### Critical

None.

### Important

**I-1. `first_free_from_16` does not terminate when no letter can be free.**
(`crates/mr-codec/src/bip85.rs:93-110`, loop at `:99`)

- **Failure scenario.** A card may use all 16 letters (spec §5c, Q32).
  Suppose the parent's letter plus `taken` (seats, the hot seat and lettered
  entries) cover all 16 letters. The loop then runs up to 2³¹ indexes.
  - Each index costs a BIP-32 master key, five hardened CKDs, the HMAC and a
    full 2048-round PBKDF2 in `Seed::from_entropy`.
  - That is weeks of CPU, and the documented refusal ("no index from 16 on
    gives a free letter") is unreachable in practice.
  - Confirmed in the probe: with every letter taken, the call had not
    returned after 20 s.
- **Reach.** The function is public and pinned by TRACE row
  `m10a_bip85_child_ge16_letter_free`. No library caller uses it yet; M13's
  reserved-child advice will.
- **Fix.** Before the loop, refuse when
  `taken ∪ {own}` has 16 letters. Also cap the loop at something sane. A
  free letter exists by then, and the expected number of tries is at most
  about 16, so a cap such as 16 + 4096 with the same refusal suffices. Add
  a test with all 16 letters taken, plus a refusal vector.

### Minor

**M-1. A test gap: the same-seed guard's `andor` handling is unpinned; a mutant survives.**
(`crates/mr-codec/src/hot.rs:403-406`; tests `m10a_guard_same_seed*`,
`crates/mr-codec/tests/m10a_hot.rs:615-706`)

- **Mutation probe.** I changed `let upto = if n.tag == Tag::AndOr { 2 } else { kids.len() }`
  to `let upto = kids.len()`, which treats `andor`'s Z as a conjunct.
- **Result.** The whole `m10a_hot` suite (25 tests) still passed.
- **Why it matters.** Under the mutant,
  `wsh(andor(pk(@0),pk(@1),pk(@2)))` with @0 and @2 on one seed is wrongly
  refused: Z is an alternative, not a conjunct. The original code is
  correct; my probe test passes on it and fails on the mutant.
- **Fix.** Add the probe's two assertions to `m10a_guard_same_seed`:
  - with seats `[A,B,A]` on that template, `Ok(vec![])`;
  - with `[A,A,B]`, refused as "conjunction".

**M-2. The letter of a multi-list "one sentence" with different entropies depends on the reading and on input order.**
(`crates/mr-codec/src/seeds.rs:759-772`, `:906-918`)

- **Mechanism.**
  - The spec accepts words valid in English and French when both readings
    give the same canonical sentence. The two share 100 words, at
    **different indices**.
  - `read_words` keeps `read[0]`, which is English, so the letter comes from
    the English entropy.
  - A French `0x02` plate of the same seed has the French entropy, and so a
    different letter.
  - The merge (`same_seed`) folds the plate into whichever input came first,
    keeping that input's entropy and language. So the seed's letter, and
    whether it needs consent (English or French), depend on argument order.
- **Failure scenario.** The seat map records the English letter. The heir
  gives only the French plate, which is the same seed. That plate reads with
  the other letter, so the seat by letter is not filled, or it collides with
  another seed's letter.
- **Probability.** Only a crafted phrase can reach this: every word must be
  one of the 100 shared words, and the checksum must hold in both lists.
  The spec's r34 N-8 ("inputs in different languages … never merge") does
  not foresee it.
- **Owner decision.** *Recommended default:* when a merge (or a one-sentence
  reading) joins inputs whose entropies give different letters, refuse and
  ask for `--seed-language`. Otherwise, pin "English first, ms-codec order"
  in E29 and derive the letter from that reading everywhere. Chinese is
  unaffected, since the shared words sit at identical indices and the
  entropy is equal.

**M-3. `--seed-language <n>=english` bypasses `create`/`upgrade`'s `0x00` non-English refusal.**
(`crates/mr-codec/src/seeds.rs:880-902`)

- **Spec.** §1a: "`--seed-language <n>=<lang>` **other than `english`** for
  a `0x00` plate is the override."
- **What the code does.** It skips the check for any `language_given: true`,
  English included.
- **Probe.** Spanish words plus the `0x00` plate of the same entropy, in
  writer mode:
  - by default: `SeedPlateNotEnglish { n: 2, token: "spanish" }`;
  - with `--seed-language 2=english`: accepted as 2 seeds.
- **Impact.** Low. The two seeds share a letter, so `create`'s
  two-seeds-one-letter refusal would still fire downstream, but with the
  wrong message.
- **Fix.** Condition the check on `r.language == SeedLanguage::English`
  (for an `Ms1Entropy` source) rather than on `language_given == false`.
  Add a row assertion for `=english`.

**M-4. `--passphrase <letter>=` counts inputs, not merged seeds.**
(`crates/mr-codec/src/seeds.rs:858-872`)

- **Spec.** §5c L3334: "accepted only when exactly one given **seed** has
  that letter", and L3338: "Before any letter test, given seeds whose
  derived BIP-39 seeds are equal … are merged".
- **Failure scenario.** One seed given twice, as its plate and its words,
  with `--passphrase G=…` is refused as "2 given seeds have letter G". The
  merge cannot come first, because it depends on the passphrase: this is a
  genuine circularity.
- **Owner decision.** *Recommended default:* keep the refusal, since it is
  conservative, but group inputs by (entropy, language) before counting.
  Identical inputs then count once. Otherwise reword it as "2 given inputs",
  and record the choice in E29.

**M-5. Stage A/B refusals without a refusal vector; the TRACE note overstates coverage.**

- **Refusals with no `m10a_refuse_*` vector:**
  - `HotChildParentMissing`, `HotParentIsChild` and `HotParentSharedLetter`
    (`hot.rs:307-355`);
  - `ChildOnColdSeat` (`hot.rs:477-518`), whose spec text is pinned ("seat
    <i> is child <len>/<i> of seed <L>…");
  - the generic `SeedMs1` (the ms-codec text);
  - the `Bip85` exhaustion from I-1.
- **Coverage.** They are covered by unit tests, but the TRACE note's claim
  of "one `m10a_refuse_*` file per refusal" (`design/TRACE_mr_v0_1.md`,
  M10a note) is not true for stages A and B. There is precedent: M4's review
  asked for "a refusal vector per M4 refusal" (`m4_hdr_corpus_refusal_kinds`).
- **Fix.** Add the vectors, plus a replay assertion that enumerates the A/B
  refusal kinds, as the kits replay already does. Otherwise correct the
  TRACE note.

**M-6. The secrets test does not cover every error path.**
(`crates/mr-codec/tests/m10a_seeds.rs:1350-1411`)

- **What it covers.** `Debug` of `SeedSet`, `SeedOptions`, `Seed`, a child
  and `Ms1Plate`, plus 7 refusals.
- **What it misses.**
  - It never exercises `SeedMs1`. That is the one path that forwards
    third-party text: ms-codec's `Display`, which is sanitized upstream and
    which I confirmed does not echo a corrupted plate.
  - Also missing: `SeedWordsAmbiguous`, `SeedLanguageOnMnemPlate`,
    `Word1NotInList`/`Word1Disagrees`, and the stage-B errors.
- **Grep of `derive(Debug`.** No struct that holds a secret derives `Debug`.
  - `Seed`, `SeedSet`, `SeedOptions` and `Ms1Plate` have manual, redacting
    impls.
  - `Input` has none.
  - `SeatKey`, `HotHistory`, `SeedSource`, `PlateKind` and `SeedLanguage`
    hold nothing secret.
  - The stage C/D types `SeatingInputs` and `KitCard` derive `Debug` but hold
    only `&SeedSet` or evaluator references, so they are redacted
    transitively. That area is for the other reviewer to confirm.
- **Fix.** Add a corrupted-plate case (asserting no 8-character window of
  the plate appears in `Display` or `Debug`) and the missing refusal kinds.
  Upstream ms-codec's leak bound then becomes a pinned invariant in `mr`.

**M-7. Printed words and word-1 strings are not zeroized.**
(`crates/mr-codec/src/seeds.rs:699-705`, `:774-778`, `:1127`)

- **Where.**
  - `SeedSet::prints` is a plain `Vec<String>`.
  - The "seed n read as …: <words>" line copies the full canonical sentence
    out of its `Zeroizing` buffer with `format!`.
  - `word1_letter` keeps the normalised word in a plain `String`.
- **Why it is only Minor.** The print is spec-mandated, and the caller will
  write it to the terminal anyway. Still, it is the only full copy of the
  secret sentence that outlives the call unscrubbed.
- **Fix.** Make `prints` a `Vec<Zeroizing<String>>`, or `Zeroizing` the
  "read as" line alone, and wrap `w` in `word1_letter`.

### Nit

**N-1. `hot_flag_check` mislabels an unknown `--hot @j`.**
(`crates/mr-codec/src/hot.rs:195-198`) A typed `@j` with no stored seat is
reported as `HotSeatTest { seat: j, rule: 1 }`: a typed index shown as
stored, with a rule-1 text. A dedicated "no placeholder @j" error, or the
template's existing typed-index error, would read better.

**N-2. `SeedWordsAmbiguous.lists` is documented wrongly.**
(`crates/mr-codec/src/error.rs:87-93`) Its doc says the lists are given "by
`--seed-language` token", but it carries display names ("English, French").

**N-3. E29 §1 omits several behavioural defaults.**
- the one-sentence letter choice (M-2);
- `=english` as an override (M-3);
- the passphrase-letter counting (M-4);
- that `SeedWordsNotInLanguage`, `SeedLanguageOnMnemPlate`, `PassphraseTwice`
  and `SeedFlagPosition` are refusals `mr` adds by default, not just
  default texts.

**N-4. The M10a vector wiring passed through an untagged state.**
At stage B GREEN (`3b67b83`), `corpus.rs` wired M10a vectors with
`provisional: Vec::new()` while `m10a_refuse_bundle_child_seat_not_hot` (an
mr1 card) already existed. `e9fc3b6` fixed this: the vector is now tagged
Q1, Q11 and Q35. Mentioned only because a per-stage checkout would have a
wrongly untagged vector.

## Judgement on the specific questions

1. **Word matcher (D8).**
   - These are all correct and verified against the lists:
     - accent stripping (NFKD, then combining marks dropped, then lower
       case);
     - 4-letter prefixes in the Latin lists only;
     - exact-match-only CJK;
     - the 1,275 shared Chinese words (one sentence, one seed);
     - English and French refused when the readings differ;
     - the "seed n read as <language>: <words>" print;
     - the `--seed-language` resolution.
   - The adversarial inputs (full-width, U+3000, mixed scripts, homoglyphs,
     ZWSP) are all handled.
   - The only issue is the M-2 letter subtlety.
2. **12-word refusal.**
   - Writer mode only, per seed, by position. A merged seed is accepted at
     either position. A derived hot child is exempt (`writer_length`).
     Recovery never refuses a seed for its length.
   - Positional passphrases are range-checked and refused when given twice.
   - The merge works on the 64-byte derived seed. The same entropy in two
     languages gives two seeds of one letter (tested with JA/ES plates). The
     same entropy in simplified and traditional Chinese gives one seed.
   - See M-3 and M-4.
3. **ms1 plates.**
   - `0x00` and `0x02` are accepted.
   - `0x03` is refused (`SeedMs1Preimage`), and so is K-of-N
     (`IsShareNotSingleString` → `SeedMs1Share`).
   - A BIP-93 master seed is refused by `inspect` HRP `ms` plus the four
     ms-codec error kinds (`SeedMs1MasterSeed`).
   - The language byte is mapped by name.
   - The consent text is verbatim the spec's §1a text (compared with the
     spec's L1099-1112).
   - The Japanese and Spanish 0x02 vectors and the accent-less Spanish
     vector are correct by my independent oracle.
4. **Hot seat.**
   - The structural test is correct against the spec's rules 1–4 and all of
     its accept and refuse vectors. Branches are §5a's innermost
     alternatives. `andor` pairs are conjunctions for rules 3 and 4, and Z is
     an alternative.
   - BIP-85 child derivation is correct.
   - The first-free search runs over 0 … 15, with floor 0 and an empty
     `HotHistory`. It excludes the parent's own letter always, and refuses
     at 16 with the spec's text.
   - The bundle-child decode rule is wired into `decode_card_bits` after the
     two-seats rule. It is skipped only when the walk fails, and decode step
     4 then refuses.
   - Same-seed guard: fingerprint first, then letters.
   - **The M6 test change is correct.** Spec §3 L1555 refuses a child entry
     whose child letter is a seat that fails the hot-seat test, and its own
     refusal vector is exactly "a 2-of-3 card whose one child entry has
     child letter B, where seat B is a `sortedmulti` key". The map
     `[0,10,1]` on `sortedmulti` fails rule 2 (root unit). The old
     `is_ok()` assertion predated the rule and was rightly replaced; the M6
     vector itself did not change.
   - **Q25.**
     - The parent's own letter is never free, in both searches.
     - Indexes 0 … 15 are reserved: `hot_entry` refuses index ≥ 16, and the
       ≥ 16 search starts at 16.
     - Non-child entries derive no children: `SeatingCard::of` and seating
       derive only from `child: Some(_)` entries.
     - The code agrees with the ruling. The one exception is I-1's
       unbounded loop.
5. **Secret handling.**
   - No secret appears in `Debug`, `Display` or errors. The `derive(Debug)`
     grep is clean.
   - `Zeroizing` holds the entropy, passphrase, seed, the matcher's
     intermediates (indices, tokens, stripped words), BIP-85's `k` and the
     HMAC output.
   - `Xpriv` is erased with `non_secure_erase` and a zero chain code.
   - bip39's `zeroize` feature is on (`ZeroizeOnDrop` on `Mnemonic`).
   - Gaps: M-6 and M-7.
6. **Vectors and robustness.**
   - Independent oracles are in place: Trezor, JP, BIP-85, BIP-93 and the
     Python child letters, which I reproduced.
   - Gaps in refusal vectors: M-5.
   - No panic on caller input was found in my probes: the internal
     `expect`s in `hot_seat_test` and `walk` rely on ids the walk itself
     assigned. There is one non-termination (I-1).
   - The mutation probe exposed a test gap (M-1).
7. **Gates.** All clean (table above).

## Counts

| Critical | Important | Minor | Nit |
|---|---|---|---|
| 0 | 1 | 7 | 4 |

The owner decisions, each with a recommended default, are M-2 and M-4.
