fold r1: closed 1/1; 13 M/N deferred

# W-14 stage 1 spec, fold r1 (mr PR #112, review r1 I1)

Opus, xhigh, fold author and architect for Brian. Base `49cf7199`; fold `e80125c5`; input
`design/agent-reports/w14-stage1-spec-r1.md` (0C/1I/8M/5N).

## What changed (line numbers at `e80125c5`)

- **Spec §11.1 Build impact (6)**, L33925-33931 and L33933-33956: the reviewer's fix
  text replaces "the four refusals … in the usage step of both verbs" and "`CreateRequest::root_letters`
  … become `Option<RootLetters>`". `CreateArgs`/`CreateRequest` hold the values as parsed
  (`root_letters: Vec<(Option<usize>, BTreeSet<u8>)>`, `grown: Vec<GrownValue>`); `rootrun::step1`
  runs the required refusal (`is_empty()`), refusals 1-4, then the `--grown` repeat (`len() > 1`);
  `RootLetters` is built after them; `mr lost-or-stolen` runs the same refusals in mr-cli before
  its step 2 and passes `Option<RootLetters>` to `lost.rs`; the API stubs follow. Decisions D1-D5
  below are written into it.
- **Spec §11.1 Build impact (9)**, L33974-33982: `grown: Vec<GrownValue>` with
  `pub enum GrownValue { None }` (stage 5 adds `Pair(u8, u8)`) on `CreateArgs`, `CreateRequest`
  and `mr lost-or-stolen`'s arguments; values through `chain_text::parse_grown`; the repeat
  refusal "where item 6 runs it". The old `Option<Vec<(u8, u8)>>` text is gone.
- **TRACE L7223** `w14s1_root_letters_refusal_order`: + library legs. `api::create` (testnet,
  `ScriptedIo::new("")`) on R3A's hand-built `CreateRequest` with two bare values gives code 2
  and rule 1's text; RNR's, with `root_first_card` false, gives T25 (AT23), not rule 1.
- **TRACE L7251** `w14s1_grown_twice_refused`: + library legs. R3A's request with two
  `GrownValue::None` gives the repeat text; with two bare values as well, rule 1's text; RNR's
  with `root_first_card` false, T25.
- **FOLLOWUPS L5305-5324**: new `w14-stage1-spec-r1-deferred-minors`, status `deferred-minor`,
  owning phase: the W-14 stage 1 build (no finding names another). It holds M1-M8 and N1-N5, each
  title quoted verbatim (checked by script against the report).
- **Checked, no change needed**: spec §5e *Root-made seats* (the "after argument parsing and
  before any card is read or any prompt" clause), §5e step 1 (its order is the one the fix
  builds), §5e *`--grown none`*, §5f `--root-letters`, `--grown none` and step 1; TRACE
  `w14s1_lost_root_letters_values`; FOLLOWUPS `w14-stage1-build-impact` (6) and (9) name no type
  and no place. No other spec, TRACE or FOLLOWUPS line names `CreateRequest::root_letters` or
  `grown`'s type (grep).

## Architect decisions (choices the fix text left open)

- **D1** Home of the new items: `RootLetters`, `GrownValue`, `parse_grown` and
  `root_letters(values) -> Result<Option<RootLetters>, String>` (refusals 1-4, then the build)
  all go in mr-codec `chain_text`, beside `parse_root_letters` and the refusal texts. Why: both
  verbs must run the same refusals, and a single function stops two copies drifting apart.
- **D2** Where they sit in `step1`: refusals 1-4 and the `--grown` repeat run on every run.
  Today's early return for a run that is not a `--root` run without `--addendum-to`
  (`rootrun.rs` L155) comes before T16, so an addendum run would skip them. They run after the
  required refusal and before T2: T2 exits 1, and §5e step 1 is "(usage)". T16, the required
  refusal, T2 and the first line keep today's condition.
- **D3** Passing the built value on: `step1` returns `Result<Option<RootLetters>, Failure>`,
  `app::create::run` passes it to `chainrun::prelude`, and `ChainRun.root_letters` holds it.
  Why: `prelude` is today's only reader of `a.root_letters` (`chainrun.rs` L611), and
  `create.rs` L1506 is its only caller. `upgrade` calls neither.
- **D4** `lost::Input::root_letters: Option<&RootLetters>` (borrowed, as today), with
  `Run::root_letters` owning it.
- **D5** `upgrade.rs`'s hand-built `CreateRequest` (L272) gives both fields empty.
- **D6** The TRACE legs join the two existing rows rather than becoming new rows, so the
  block's 70 rows and Build impact (11) stay true. They live in `w14s1_cli.rs` and reach
  `mr_codec::api` as `api_parity.rs` does. `ScriptedIo::new("")` makes a check placed after a
  prompt fail the leg.

No prior ruling changed; no STOP.

## Verified by running it

- clap 4.6.7 (the lockfile's), probe crate `/scratch/cache/w14s1-fold1/clapprobe`.
  `Vec<(Option<usize>, BTreeSet<u8>)>` with a `value_parser` fn keeps
  `--root-letters B,D --root-letters B,D --root-letters 1:E` as 3 entries (rule 1 is
  representable). `Vec<GrownValue>` keeps `--grown none --grown " NONE "` as 2 (the repeat is
  representable). Without `--addendum-to`, `requires` gives `MissingRequiredArgument`;
  `--grown K=D` gives `ValueValidation`.

**Allowlist delta:** none (`scripts/trace-quote-allowlist.txt` unchanged; no W14S1 row in it).

## Gate (final content, each run once, captured in `/scratch/cache/w14s1-fold1/`)

- `python3 -I scripts/trace-quote-check.py`: rc 0. "4215 rows with a Quote column: 3594 quote
  spec text, 621 cite none; 211 rows with a quote the spec does not hold (214 pieces: 0 new,
  214 allowlisted); 0 stale allowlist entries; 0 unparsed".
- `python3 -I scripts/test_trace_quote_check.py`: rc 0, "Ran 22 tests … OK".
- `bash scripts/api-stub-check.sh` (the API spec §11 stub check): rc 101 at HEAD `49cf7199`.
  Error E0259, "the name `mr_codec` is defined multiple times": the script appends
  `extern crate self as mr_codec;`, which `crates/mr-codec/src/lib.rs` L7 has had since the API
  build. This failure predates the fold, which changes no code or stub. The build needs that
  line dropped from the script before the stub check can confirm item 6's stub follow-up.
  Logged in `/scratch/code/papercuts.md`, not fixed here.
  `scripts/api-spec-check.py` was not run: `SPEC_mr_codec_api.md` is unchanged.
