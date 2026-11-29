# FIX: `mr` sends an index-`s` ms1 string to `ms combine`, which refuses it (bh-mr-ms-s-index)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-24. Small track. Grade I under P8 (a backtick command name is a
printed command; it fails as printed). Not a funds path: the refusal stays a refusal, exit 1 unchanged, no card,
seat binding or key changes.

Base: `origin/master` = `e9789e446`. Source: coordinator `agent-reports/review-fix-bh-ms46-r11.md` I-3 (L71-81, run
on this same `e9789e446`), the refugium copy of ms #46's bh-ms-R11 defect; M-4 and N-1 weighed in section 1.2. The
wording follows the ms side as merged (mnemonic-secret `907a327`, PR #41, head `1bed05af`: ms-codec `error.rs:253-260`,
"this is the secret share of a K-of-N set (threshold '<T>', index 's'); it is the secret itself, not a distributed
share, and `ms combine` does not take it") and the tk FIX (mnemonic-toolkit `fix/tk-ms-s-index` `fbdd5cff`,
`design/FIX_tk_ms_s_index_remedy.md` R1), in mr's own names and form (`seed <n>: …`, the `ms1 set` noun).

## 0. Source files this FIX changes

1. `crates/mr-codec/src/error.rs` (new variant after `SeedMs1Share`, L1239-1243; `SeedMs1Share`'s text, R2)
2. `crates/mr-codec/src/seeds.rs` (the `IsShareNotSingleString` arm L445; `read_ms1`'s doc L407-413)
3. `crates/mr-codec/src/corpus_m10a.rs` (the index-`s` vector beside `m10a_refuse_ms1_share`, L331-365)
4. `crates/mr-codec/tests/vectors/` (one new file, `m10a_refuse_ms1_share.json`'s `refusal`, `manifest.json`)
5. `crates/mr-codec/tests/m10a_seeds.rs`, `crates/mr-codec/tests/m9_guard.rs`, `crates/mr-cli/tests/m13a_create_seeds.rs`
6. `design/SPEC_refugium_mr1.md` §1a L10595-10599, `design/SPEC_ERRATA_mr_v0_1.md` (new erratum),
   `design/TRACE_mr_v0_1.md`, `scripts/trace-runs-rows.txt`
7. `CHANGELOG.md` `## Unreleased`; `ci/toolkit-manual.rev` (section 8)

No flag, verb, exit code, stdout line or `api` structured value changes. ms-codec is not bumped (0.9.0, `Cargo.lock`);
mr builds both texts itself (`IsShareNotSingleString`'s `Display` never reaches the holder in mr).

## 1. The defect, measured

### 1.1 Where it is

`read_ms1` (`seeds.rs:445`) maps every `ms_codec::Error::IsShareNotSingleString { threshold, index }` to
`Error::SeedMs1Share(n)`, whatever the index. Its text (`error.rs:1239-1243`) is
``seed {n}: this is one share of a K-of-N ms1 set: combine the shares first (`ms combine`) and give the result``.
At share index `s` the string is the secret itself (BIP-93 "Unshared Secret": "When the share index of a valid codex32
string (converted to lowercase) is the letter "s", we call the string a codex32 secret"), and `ms combine` refuses it.
Separately, the printed command `ms combine`, bare, fails for every index: it takes the shares as arguments or `-`
(stdin) and exits 64 without them (measured below; R2).

Every surface: `read_ms1` is called by `read_seeds` (`seeds.rs:1220`) and by root mode's `read_root_form`
(`root.rs:161`), which maps every non-`SeedMs1` error to `RootForm` (not this text; unchanged). `read_seeds`' only
non-corpus callers are `SeedView::read_with` (`app/seat.rs:268`), reached by `read`/`read_mapped` from every `--seeds`
verb: `create` (`create/seedrun.rs:148`), `upgrade` and `verify` (`verify.rs:398,627`, `verify/parentage.rs:215`),
`member` (`member.rs:274`), `address` (`address.rs:218`), `export` (`export.rs:278`, maps only `SeedCount`); and
mr-sitting's `brought::parse` (`crates/mr-sitting/src/brought.rs:97`), which drops the error for its own
`Refusal::Ms1` text (no command; unchanged, section 9). All CLI paths print the error through
`Failure::from` -> `public_text` (default arm, `Display`), prefixed `mr: `, exit 1. Verbs taking `--seeds`, from each
verb's `--help` (`target/debug/mr`, `e9789e446`): create, upgrade, verify, member, address, export.

### 1.2 Accept or refuse (decided: refuse; accepting is a new input kind)

BIP-93 L169 (raw text, `bitcoin/bips` master `bip-0093.mediawiki`, sha256 `c847c6e5…784ec`): "For an unshared secret,
the threshold parameter (the first character of the data part) is ignored (beyond the fact it must be a digit for the
codex32 string to be valid). We recommend using the digit "0" for the threshold parameter in this case." So reading
an index-`s` threshold-2..9 string as the plate it encodes would be BIP-93 conformant (review M-4). It is not taken
here: spec §1a (L10465-10472) defines a Refugium ms1 plate as "a single string, threshold `0`, share index `s` and id
`entr`", so accepting widens what `--seeds` reads (a new input kind; spec rule change), ms-codec 0.9.0's `decode`
refuses it before the payload is read (`envelope.rs:144`, threshold checked before tag and prefix), and ms (PR #41) and
tk (`fbdd5cff`) both refuse it and file the read path as Minor (`ms-secret-share-read-path`). The seed it would give
is the same entropy, so nothing a card or seat binding holds would differ; the option is filed as a FOLLOWUPS line
(section 9) for the architect, not built.

A refusal must name a working next step (brief). `ms split` never emits the index-`s` share (measured: a 2-of-3 split
prints indices `q`, `p`, `z`); a holder has one from a BIP-93 recovery by hand or by another tool (BIP-93 L520,
"Recovered secret seed with index `S`"), so the distributed shares it came from exist, and `ms combine --to ms1 -`
over K of them prints the threshold-0 plate `mr` reads. That is the next step R1 names.

### 1.3 RED, run on `e9789e446` (cargo 1.85.0, `--locked`, signet only)

`S` = `ms12entrsqpzc9rm5uuchv8sn77ry7pk0lepqkgy9d3h6stjdd`: `Codex32String::from_seed("ms", 2, "entr", Fe::S,
0x00 ‖ test_entropy(4, "share", 16))`, the bytes of `m10a_refuse_ms1_share`'s share with index `s`. The codec and CLI
rows were run as scratch tests (sections 4.1, 4.3 bodies with `eprintln!` of the got text; reverted, nothing
committed):

    codec  read_ms1(1, S)                -> Err, Display:
           seed 1: this is one share of a K-of-N ms1 set: combine the shares first (`ms combine`) and give the result
    codec  read_ms1(1, S.to_uppercase()) -> the same line
    codec  read_seeds(&[S], default)     -> the same line
           (k = 3 and 9: the same line; m10a_seeds_ms1_share_refused, index `a`: PASS, unchanged)
    cli    mr create <OH fixture> --seeds S   (oh() in m13a_create_seeds.rs)   -> rc 1, stderr:
           mr: seed 1: this is one share of a K-of-N ms1 set: combine the shares first (`ms combine`) and give the result

The printed command, run (ms 0.21.0 built from mnemonic-secret `origin/master`, which holds #41, not the installed 0.20.4; `two.txt` = two distributed shares of a 2-of-3 `ms split` of
the BIP-39 all-`abandon … about` phrase, test data):

    $ printf '%s\n' S | ms combine                   -> rc 64: error: the following required arguments were not provided: <SHARES|--in <FILE>>
    $ ms combine < two.txt                           -> rc 64 (the same; R2: bare `ms combine` fails for any index)
    $ printf '%s\n' S | ms combine -                 -> rc 2: error: the secret share (index 's') must not be combined; supply only distributed shares (the secret is the recovery target)
    $ printf '%s\n' S | ms combine --to ms1 -        -> rc 2 (the same line)
    $ ms combine --to ms1 - < two.txt                -> rc 0, stdout ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f

## 2. Spec delta (rules)

**R1.** When `decode` refuses a `--seeds` ms1 string as `IsShareNotSingleString` and its share index is `s`
(compared ASCII-case-insensitively), `mr` refuses it with the R1 text: the string is the secret share, it is the
secret itself and not a distributed share, `ms combine` does not take it, and the next step is to combine `<T>` of
the set's distributed shares with `ms combine --to ms1 -` and give the result. `<T>` is the string's threshold digit
as decoded. The text never quotes the string. New error variant `Error::SeedMs1SecretShare { n: usize, threshold:
char }` (the enum is `#[non_exhaustive]`, `error.rs:1193`; additive).

**R2.** At any other share index the refusal keeps `SeedMs1Share(n)` and its meaning, and its printed command becomes
the runnable `ms combine --to ms1 -` with the same stdin instruction. (Severable: R2 fixes the same P8 defect on the
adjacent arm, measured in 1.3; if the architect keeps R2 out of this FIX, R1 stands alone and section 4.4 drops.)

Unchanged: exit 1, the `mr: ` prefix, stderr only, stdout (nothing added), every other ms1 refusal, root mode's
`RootForm`, mr-sitting's text, ms-cli's own refusal.

### Exact printed texts (one stderr line each; `<n>` the input's position in `--seeds`, `<T>` the digit `2`-`9`)

| input | today | after the fix |
|---|---|---|
| index `s` (or `S`) | ``mr: seed <n>: this is one share of a K-of-N ms1 set: combine the shares first (`ms combine`) and give the result`` | ``mr: seed <n>: this is the secret share of a K-of-N ms1 set (threshold '<T>', index 's'); it is the secret itself, not a distributed share, and `ms combine` does not take it; combine <T> of the set's distributed shares with `ms combine --to ms1 -` (after entering the shares, one per line, press Enter, then ctrl+d, or ctrl+z then Enter on Windows) and give the result`` **PROPOSED (architect confirms; WORDING_REVIEW)** |
| any other index | ``mr: seed <n>: this is one share of a K-of-N ms1 set: combine the shares first (`ms combine`) and give the result`` | ``mr: seed <n>: this is one share of a K-of-N ms1 set: combine the shares first with `ms combine --to ms1 -` (after entering the shares, one per line, press Enter, then ctrl+d, or ctrl+z then Enter on Windows) and give the result`` **PROPOSED (R2; architect confirms; WORDING_REVIEW)** |

Wording sources: the R1 clause order and "does not take it" are ms #46's (review N-2's "refuses it" alternative is
not taken, to match ms and tk); "K-of-N ms1 set" is mr's existing noun (review N-1's set-free form is the architect's
call, filed with ms's `ms-r11-text-wording-nits`); the stdin instruction is mr's own for `ms repair --ms1 -`
(`seeds.rs:492`), "the ms1 string" -> "the shares, one per line"; `--to ms1` makes the result one ms1 string, the form
`--seeds` reads (ms's default `--to phrase` prints four labelled lines).

### Spec text (§1a, replacing L10595-10599 "and one share of a K-of-N set (threshold 2 … 9, which ms-codec's `decode`
rejects as `IsShareNotSingleString`): "this is one share … give the result"."), exactly:

> and one share of a K-of-N set (threshold 2 … 9, which ms-codec's `decode` rejects as `IsShareNotSingleString`):
> "this is one share of a K-of-N ms1 set: combine the shares first with `ms combine --to ms1 -` (after entering the
> shares, one per line, press Enter, then ctrl+d, or ctrl+z then Enter on Windows) and give the result", or, at share
> index `s` (either case: BIP 93's unshared secret, whose threshold is ignored, which `ms combine` refuses), "this is
> the secret share of a K-of-N ms1 set (threshold '<T>', index 's'); it is the secret itself, not a distributed share,
> and `ms combine` does not take it; combine <T> of the set's distributed shares with `ms combine --to ms1 -` (after
> entering the shares, one per line, press Enter, then ctrl+d, or ctrl+z then Enter on Windows) and give the result"
> (`<T>` its threshold digit; errata E<next>).

§5c L17245 ("a hashlock-preimage plate or one share of a K-of-N ms1 set is refused (§1a)") is unchanged (the secret
share is a K-of-N string; §1a gives both texts).

### Erratum (SPEC_ERRATA, appended after E103; the next free number at build, E104 on `e9789e446`)

> ## E<next> (erratum): an index-`s` K-of-N ms1 string is refused as the secret share, and the share refusal's command runs (bh-mr-ms-s-index)
>
> §1a. A `--seeds` ms1 string of threshold 2 … 9 at share index `s` was refused as "one share of a K-of-N ms1 set:
> combine the shares first (`ms combine`)", which `ms combine` refuses (the secret share is never a combine input),
> and `ms combine` printed bare exits 64 for any share (it takes the shares as arguments or `-`). The index-`s` string
> now has its own text naming what it is and the runnable `ms combine --to ms1 -` over the set's distributed shares;
> the other-index text names the same command. Reading the index-`s` string as the seed it encodes (BIP 93 L169) is
> not done here (FOLLOWUPS `mr-secret-share-read-path`). Exit 1, stdout and every other refusal are unchanged.

## 3. Code delta (prose; the builder writes it)

- `error.rs`: after `SeedMs1Share`, `SeedMs1SecretShare { n: usize, threshold: char }` with the R1 text (`{n}`,
  `{threshold}` twice), doc line "The secret share (index `s`) of a K-of-N ms1 set (spec §1a)"; field docs `/// The input position.` on `n` (as `SeedMs1`'s, `error.rs:1260`) and `/// The string's threshold digit, '2' … '9', as decoded.` on `threshold`. `SeedMs1Share`'s text
  becomes R2's.
- `seeds.rs:445`: the arm binds `threshold, index`; `index.eq_ignore_ascii_case(&'s')` ->
  `SeedMs1SecretShare { n, threshold }`, else `SeedMs1Share(n)`. `read_ms1`'s doc names both variants.
- `corpus_m10a.rs`: a `secret_share` string built as `share` is (L331-342) with `Fe::S` for `Fe::A`; a case
  `("m10a_refuse_ms1_secret_share", "m10a_seeds_ms1_secret_share_refused", one(vec![secret_share]))` directly after
  `m10a_refuse_ms1_share` (L361-365). Regenerate with `target/debug/mr vectors --out crates/mr-codec/tests/vectors`;
  the diff is exactly the new `m10a_refuse_ms1_secret_share.json` (input `S`, `refusal` the R1 line without `mr: `,
  `<n>` 1, `<T>` 2), its `manifest.json` entry, and `m10a_refuse_ms1_share.json`'s `refusal` (R2).

## 4. RED rows (expected after the fix; RED output in 1.3)

4.1 `m10a_seeds_ms1_secret_share_refused` (new, `crates/mr-codec/tests/m10a_seeds.rs`, after
`m10a_seeds_ms1_share_refused`): for k in 2, 3, 9, the index-`s` string `bip93(k, "entr", 0x00 ‖ test_entropy(4,
"share", 16))`: `read_ms1(1, s)` and `read_ms1(1, s.to_uppercase())` are `Err(SeedMs1SecretShare { n: 1, threshold:
char::from(b'0' + k) })`, `read_seeds(&[s])` the same, and its `Display` is R1's text with `<n>` 1, `<T>` k, not containing `s`. RED: the
Display leg fails (1.3); the variant leg does not compile before the fix (the builder runs the Display leg first).

4.2 `m10a_seeds_ms1_share_refused` (changed): keeps its variant asserts; adds `Display` == R2's text with `<n>` 1.
RED: the Display leg fails (today's text).

4.3 `m13a_create_ms1_secret_share_refused` (new, `crates/mr-cli/tests/m13a_create_seeds.rs`): `oh().with(&["--seeds",
S]).run()`: `code(&o, 1)`, stderr holds the line `mr: ` + R1 (`<n>` 1, `<T>` 2), stderr does not hold `S`. Here `S` is a real recovery: A and B (below) parsed with `Codex32String::from_string`,
`S` = `Codex32String::interpolate_at(&[A, B], Fe::S)`, which carries the set's random id and threshold 2 (review M-4). Run what
you print: `cmd = fj2_common::backticked_command(&err(&o), "ms combine --to ms1")`; with ms-cli present
(`jf8_pr64::tool_bin("MR_TEST_MS_BIN", "/scratch/cache/ci-tools/bin/ms", "ms-cli")`), `run_tool` of `printf '%s\n'
S | <cmd>` exits non-zero with stderr holding "secret share"; `run_tool` of `printf '%s\n%s\n' A B | <cmd>`, A and B
shares 0 and 1 of `ms_codec::encode_shares(Tag::ENTR, Threshold::new(2), 3, &Payload::Entr(test_entropy(4, "share",
16)))`, exits 0 with stdout (trimmed) equal to `ms_codec::encode(Tag::ENTR, &Payload::Entr(<same>))`, and
`mr_codec::seeds::read_ms1(1, <that>)` is `Ok`. RED: the stderr leg fails (1.3).

4.4 `m13a_create_ms1_share_combine_runs` (new, same file; R2): the index-`a` share of 4.3's set (`encode_shares`
share 0) as `--seeds`: code 1, stderr `mr: ` + R2; `cmd = backticked_command(&err(&o), "ms combine")` is
`ms combine --to ms1 -`, and with ms-cli present `printf A B | <cmd>` exits 0 with the same plate. RED: today the
backticked command is bare `ms combine`, which exits 64 (1.3).

Vector: `m10a_refuse_ms1_secret_share` (corpus, section 3), checked by the existing corpus test (`m10a_seeds.rs`
L1606, `got == j["refusal"]`).

## 5. Spec-sentence to row coverage map

| spec sentence (section 2) | rows |
|---|---|
| index `s` (either case) is refused with R1 | 4.1, 4.3, vector |
| `<T>` is the threshold digit | 4.1 (k = 2, 3, 9) |
| the next step runs: `ms combine` refuses `s`, combines K distributed shares into a plate `mr` reads | 4.3 |
| other index: `SeedMs1Share`, R2 text | 4.2, 4.4, `m10a_refuse_ms1_share` vector |
| R2's command runs | 4.4 |
| never quotes the string | 4.1, 4.3 |

## 6. Tests that change

- `m10a_seeds.rs`: `m10a_seeds_ms1_share_refused` (4.2); the every-kind set (L1614-1617) gains `"SeedMs1SecretShare"`
  after `"SeedMs1Share"`; `assert!(seen >= 19, …)` (L1612) becomes `>= 20`.
- `m9_guard.rs` `every_error()` (L4627): `Error::SeedMs1SecretShare { n: 3, threshold: '2' }` after `SeedMs1Share(3)`.
- `tests/vectors/m10a_refuse_ms1_share.json` (`refusal`, R2), `manifest.json` (new entry), new
  `m10a_refuse_ms1_secret_share.json`.
- New: 4.1, 4.3, 4.4. No snapshot holds either text (`grep -rn "combine the shares first" crates` hits only
  `error.rs:1241` and `tests/vectors/m10a_refuse_ms1_share.json:14`, measured).

## 7. TRACE (`design/TRACE_mr_v0_1.md`)

Row L298 (`m10a_seeds_ms1_share_refused`) keeps its quote ("this is one share of a K-of-N ms1 set: combine the shares
first", still a substring of the new spec text). After L14839, a blank line, then `## FIX mr-ms-s-index (errata E104)`, a blank line, the sentence ``Spec §1a, the K-of-N ms1 refusals (FIX `design/FIX_mr_ms_s_index_remedy.md`); rows in `crates/mr-codec/tests/m10a_seeds.rs` and `crates/mr-cli/tests/m13a_create_seeds.rs`.``, a blank line, then exactly:
```
| Spec § | Line | Quote | Rule (short) | Kind | Phase | Test-row prefix | Gate |
|---|---|---|---|---|---|---|---|
| §1a | L10599 | "this is the secret share of a K-of-N ms1 set (threshold '<T>', index 's')" | an index-`s` ms1 string of threshold 2 … 9, either case, is refused as the secret share (`SeedMs1SecretShare`), `<T>` its threshold digit; the text does not quote the string | P | MSSI | m10a_seeds_ms1_secret_share_refused |  |
| §1a | L10601 | "combine <T> of the set's distributed shares with `ms combine --to ms1 -`" | `create`, index-`s` string: exit 1 and that line; its `ms combine --to ms1 -` run as printed refuses the string and turns 2 distributed shares into a plate `--seeds` reads | P | MSSI | m13a_create_ms1_secret_share_refused |  |
| §1a | L10597 | "combine the shares first with `ms combine --to ms1 -`" | `create`, index-`a` share: exit 1 and that line; its `ms combine --to ms1 -` run as printed turns 2 shares into the plate | P | MSSI | m13a_create_ms1_share_combine_runs |  |
```
`scripts/trace-runs-rows.txt` gains, at its end, `["m13a_create_ms1_secret_share_refused", "printed"]`, `["m13a_create_ms1_share_combine_runs", "printed"]` and `["m10a_seeds_ms1_secret_share_refused", "not printed"]` (the advisory check flags that row by its test; measured).
`trace-quote-check.py` and
`trace-runs-check.py`: 0 misses after the build.

## 8. CHANGELOG, toolkit manual, pin

`CHANGELOG.md` `## Unreleased`, one bullet:

> - `mr` refuses a `--seeds` ms1 string at share index `s` of threshold 2 … 9 as the secret share: "seed <n>: this is
>   the secret share of a K-of-N ms1 set (threshold '<T>', index 's'); it is the secret itself, not a distributed
>   share, and `ms combine` does not take it; combine <T> of the set's distributed shares with `ms combine --to ms1 -`
>   (…) and give the result". It sent the holder to `ms combine`, which refuses the secret share; the K-of-N share
>   refusal now names the runnable `ms combine --to ms1 -` too (bare `ms combine` exits 64) (erratum E<next>).

Toolkit manual (`docs/manual/src/40-cli-reference/45-mr.md` at toolkit `4bfa645f`): no text change. The chapter quotes
none of the four ms1-kind refusals (preimage, K-of-N share, BIP 93 master seed, other; `grep -n "K-of-N\|ms combine"`
finds no hit in it, measured), so nothing it says goes stale. `ci/toolkit-manual.rev` is set to toolkit `master` at
build (CLAUDE.md: a printed-text change bumps the pin).

## 9. FOLLOWUPS (listed in the report; direct-pushed after merge, never in this PR), gate, points for the architect

Proposed lines (`coordinator/docs/followups-format.md`):

- `[mr-secret-share-read-path]` open, M, input: `--seeds` does not read a threshold 2-9 index-`s` ms1 string as the
  plate it encodes, though BIP-93 L169 ignores its threshold (ms's `ms-secret-share-read-path`).
- `[mr-sitting-ms1-share-text]` open, N, ux: mr-sitting's `Refusal::Ms1` tells the holder of any K-of-N share
  (index `s` or not) to "type it again" (`brought.rs:41-43,58-60`).
- New mr row (I, P8; filed as FOLLOWUPS `mr-ms1-share-checksum-remedy`): a `--seeds` K-of-N ms1 string (threshold 2 … 9, any index) that fails its checksum gets `ms repair --ms1 -` (`seeds.rs:487-494`), which refuses every K-of-N string (ms 0.21.0, rc 2); it never reaches R1 or R2. Measured in review r1 I-1.

Gate (CLAUDE.md "Phase close", one run each, to files under `/scratch/cache`): `cargo nextest run --locked
--build-jobs 6 -j 6` (with `MR_TEST_MS_BIN=<ms built from mnemonic-secret origin/master, 0.21.0, which holds #41: `cargo build --locked -p ms-cli` in its own target dir> MR_REQUIRE_TOOLS=1` so 4.3 and 4.4 run their ms legs; the installed `~/.cargo/bin/ms` is 0.20.4 and is not used),
`cargo test --locked --doc`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, the doc job,
`bash ci/repro/vendor-freshness.sh`, `python3 scripts/trace-quote-check.py`, `python3 scripts/trace-runs-check.py`,
and the three new rows plus `m10a_seeds_ms1_share_refused` by exact name (`-E 'test(/(^|::)<row>$/)'`), count 4.

Points for the architect: the two PROPOSED texts; R2's scope (severable); accept vs refuse (1.2, refuse built).
