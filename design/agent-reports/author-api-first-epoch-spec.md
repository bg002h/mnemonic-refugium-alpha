author api-first-epoch-spec: SPEC_mr_codec_api.md §3.10 (`api::first_receivable_epoch`) written; 3 STOPs left open in the section as O-1 to O-3

# Record: author of `design/SPEC_mr_codec_api.md` §3.10, `api::first_receivable_epoch`

Base: origin/master `fe4e09b8fb08da7f902b0bb88944c34a12882e0b`. Branch
`spec/api-first-receivable-epoch`, worktree `/scratch/cache/wt-mr-spec-first-epoch`.
Brief: coordinator `briefs/mr-api-first-epoch-spec-author.md`. Inputs: the
architect report (coordinator `agent-reports/architect-receive-refuges-epochs.md`,
lines 14-25 and 45-92) and its cards (`/scratch/cache/arch-receive-refuges/cards/`).

## What I wrote

- `design/SPEC_mr_codec_api.md` §3.10 (inserted after §3.9, before §4): the
  call's signature; the request struct (fields, types, defaults, doc
  comments); the body as eight numbered steps, each quoting the `address`
  line it copies; the value (what it promises and what it does not: the
  deadline guardrail only); the outcome's report, exactly; the refusals with
  code, text and source line; "what does not change" (no flag, no printed
  text, no toolkit manual change, no `ci/toolkit-manual.rev` bump); the open
  points O-1 to O-3; the fixtures (three signet cards, remade by three
  printed `mr create` runs); 37 value rows; 12 other printed rows; 28 code
  quotes; the ten tests (file, helpers, what each checks); ten TRACE rows in
  the API form (phase `APIFE`); the RED rows and the build gate.
- `scripts/api-first-epoch-spec-gate.sh` (new; one row in `scripts/README.md`).
- `design/FOLLOWUPS.md`: entry `rw-receive-first-epoch` (`owed-to-build`).
- No production code. TRACE, `trace-runs-rows.txt` and the stub are left to
  the build, as the section says, because the call's name and its `None` arm
  are open.

## How the expected values were obtained

1. The three cards were remade with `mr create` built from this worktree.
   The inputs come from each card's re-mint item in the architect's
   `*-create.out`. Set ids 20ff6d4daf365b43, 93f0764514af303c and
   b2b67d85ca0db6dc are the architect's, and the strings are byte-equal to
   `A.card`, `B.card` and `C.card`.
2. For each row, the value e was found by running the real `mr address`,
   epochs 0 upward, until one was not refused on the deadline. Every refusal
   below it was checked to be "mr: deadline: …". The 27 sweep rows agree
   with the architect's `sweep.txt` (address(current-1) exit 0 at
   deadline-4500 and -4320, exit 1 from -4319).
3. Cross-check against the codec itself. A scratch example
   (`crates/mr-codec/examples/probe_first_epoch.rs`, never committed,
   deleted; copy at `/scratch/cache/mr-first-epoch-work/probe_first_epoch.rs`)
   ran the body exactly as §3.10 steps 1-8 specify, with
   `chain_handout_steps(.., None, false, ..)`, over all 37 rows. Each value
   equals the `address`-derived one. Each outcome has one stdout line, the tip
   line, and one stderr line, the card's AT1 note. The probe also gave:
   - The refusal outcomes for shape 2 on B (code 2, note then T14's three
     lines), the bad checksum (code 1), height 500,000,000 and time 0
     (code 1). Each equals `mr address`'s text.
   - `None` for A at 330,000 with `min_lead` 4,294,967,295, and for A at
     (499,950,000, 4,294,967,295).
   - That `TipLeadOverflow` is not reached at the largest `u32` lead.

## Gate output (`bash scripts/api-first-epoch-spec-gate.sh`, final head)

Run at `e81de2dc` (`MR=target/debug/mr`), exit 0; per check kind: 1 fixtures, 12 printed rows, 37 value rows, 28 quotes, 61 cites; no FAIL line:

    GATE: PASS (139 of 139 checks pass)

Red once on a broken row: a copy of the spec with the row "A `None` 1255681
… `Some(1)`" changed to `Some(0)`. Run as
`MR=target/debug/mr bash scripts/api-first-epoch-spec-gate.sh <copy>`, it exits 1:

    FAIL value `api_first_epoch_one_refuge_sweep` A shape=`None` h=1255681 min_lead=30 (default): at 0: exit 1, expected exit 0, "member (1, 0): chain 66, receive chain; shape 0 (id e147e6c5)"; at -1: exit 2, expected exit 1, "mr: deadline: height 1,260,000 (estimated between 2044-07-14 and 2044-07-17): closer than --min-lead to the tip"
    GATE: FAIL (136 of 137 checks pass)

`--self-test`: exit 0; `CAUGHT value moved up`, `CAUGHT exit changed`, `CAUGHT quote changed`, `CAUGHT cite past end`, `SELF-TEST: PASS (4 of 4 plants caught)`.

## Repo CI run locally (once, to a file; `cargo 1.85.0`, `--locked`, nextest `-j 8`, no `--release`)

Log `/scratch/cache/mr-first-epoch-work/ci.log`; every step `RESULT 0`: `ci/run-decision-test.sh`, `sha256sum --check --strict ci/shared-ci.sha256`, `ci/code-docs-check.test.sh`, `ci/code-docs-check.sh`, `scripts/pr-merge-check.test.sh`, `cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast -j 8` ("Summary [ 743.990s] 4549 tests run: 4549 passed (7 slow), 34 skipped"), `cargo test --locked --workspace --doc --all-features`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, `cargo fmt --all --check`, `RUSTDOCFLAGS=-D warnings cargo doc --locked --workspace --no-deps --document-private-items --all-features`, `ci/repro/vendor-freshness.sh` and its test, `scripts/trace-quote-check.py`, `scripts/test_trace_quote_check.py`, `scripts/trace-runs-check.py`, `scripts/test_trace_runs_check.py`, `scripts/api-stub-check.sh`, the new gate and its `--self-test`.

Not run locally: `regtest` (needs Bitcoin Core; no code changed),
`manual-mr` (pin `ci/toolkit-manual.rev` unchanged; no flag or printed
text), `test-windows`, `test-macos`.

## STOPs (each left open in the section; the build waits)

- **O-1 (STOP): what `None` gives the caller.** The brief requires the
  section to decide it, and it also lists it as a STOP when neither the
  architect nor `address` settles it. Neither does. The architect's walk
  step 14 *proposes* "the new call's refusal shown as §4.1.1 code 1", which
  needs a new text, and the brief forbids new text. The call's `Option`
  return type suggests `Ok((0, None))`. The options are written out in O-1:
  (a) code 0 and no text; (b) code 1 with a new text; (c) code 1 reusing an
  existing text.
- **O-2 (STOP): the hand-out chain steps.** `address` runs
  `chain_handout_steps(.., a.kits_updated, true, ..)` (`address.rs:21`):
  AT6 for a retired card, and AT3 for a later card unless `kits_updated`
  is its digest. The ruled request has no `kits_updated`, so the call
  cannot refuse "exactly as `address`" on later cards. Options: (a)
  `handout` false; (b) add `kits_updated`; (c) `handout` true and
  `kits_updated` `None`. None of the rows reaches this point (all three
  cards are first cards).
- **O-3 (STOP): the request type's name.** The architect named the call
  but not its request. `FirstReceivableEpochRequest` is a placeholder.

## Findings

- **Minor M-1 (author's call, for review).** The outcome's report is
  specified as exactly what `address`'s steps 1-6 write: the AT1/AT2 note,
  card and tip warnings, and the tip line on stdout. It is never prefixed
  "shape k: ". Following `address`'s own code path, this adds no text. The
  other choice, an empty report, would need new code to suppress lines. If
  the wallet shows `stderr()` on a refusal, this is what it shows, which
  matches `address`.
- **Minor M-2.** The coordinator's script catalog
  (`coordinator/scripts/catalog/mnemonic-refugium.tsv`) has no row for the
  new gate. It lives in another repository, outside this brief. The mr
  repo's own `scripts/README.md` row was added. The catalog's mr TSV also
  lacks the earlier spec gates (`w14s2-s2-spec-gate.sh`,
  `w14s3-spec-gate.sh`).
- **Nit N-1.** `scripts/api-spec-check.py` (citations of this spec, at
  `--base f8f8b786` only, not in CI) was not run. §3.10's cites are at
  `fe4e09b8` and are checked by the new gate.
- **Observation.** The agreement between the value and `address`'s
  deadline guardrail is shown at the 37 rows' tips only, not proved for
  every tip. The section says so ("At every tip of the rows below"). The
  two code paths differ: `try_first_receivable_epoch` and the guardrail's
  per-member check. A disagreeing tip found later is a defect.

## Not covered

- The call itself: it does not exist. Values are checked through `mr
  address` (the property) and, once, through the scratch probe of the body.
- The test and TRACE row text; the `None` outcome; O-2 and O-3.
- Whether a quoted line is the line the prose means: the gate checks that
  the text is on that line.
- A cite's content beyond its existence.
- Line order within a stream.
- The coordinator catalog (M-2).

Counts: 0 Critical / 0 Important / 2 Minor / 1 Nit; 3 STOPs (O-1, O-2, O-3)
