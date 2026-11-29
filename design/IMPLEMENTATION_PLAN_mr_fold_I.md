# IMPLEMENTATION PLAN — fold I: one `mr1` card per seed set (backup only)

> **Status: BUILT (FI-1..FI-10 GREEN, final review 0C/0I at e8dee23f); FI-12 manual owed.**
> Plan history: **GREEN (R0 r6, owner 01:21 UTC)** (2026-10-08; r6 reports
> `…-r6-spec.md` (RA6, 0C/0I/4M/2N) and `…-r6-build.md` (RB6, 0C/1I/2M/2N);
> RB6-I1 folded, no further review, by the owner's choice (a));
> r5 reports
> `…-r5-spec.md` (RA5, 0C/0I/4M/1N) and `…-r5-build.md` (RB5, 0C/3I/3M/2N);
> folded at the owner's choice (00:52 UTC): RB5-I1..I3, RA5-M2, RA5-M4;
> r4 reports
> `…-r4-spec.md` (RA4, 0C/2I/2M) and `…-r4-build.md` (RB4, 0C/2I/4M/1N);
> r3 reports
> `…-r3-spec.md` (RA3, 0C/2I/1M) and `…-r3-build.md` (RB3, 0C/2I/3M/2N);
> r1 reports
> `design/agent-reports/R0-mr-fold-I-r1-spec.md` (RA, 0C/6I/8M) and
> `…-r1-build.md` (RB, 1C/10I/4M/2N); r2 reports `…-r2-spec.md` (RA2,
> 0C/1I/5M) and `…-r2-build.md` (RB2, 0C/5I/5M/2N); fold maps §11).
> **O5 ruled** (owner, 2026-10-07 23:56 UTC, decision card "Check every
> seat"): `create/sibling.rs` and `history.rs` run over every card seat
> (D3). Base: `origin/master`
> `11b3cdde` (merge of spec PR 74), branch `claude/fold-i-build`.
> **Normative source:** `design/SPEC_refugium_mr1.md` at `11b3cdde`. Where
> this plan and the spec disagree, the plan is the defect, except where an
> owner ruling below says otherwise (the `verify.rs` deviation, §2 D3).
> Spec citations are § and line **at `11b3cdde`**. Code citations are file
> and line **at `11b3cdde`**. The spec's Build impact cites lines at
> `aed8ff0e`, which are mapped here by a difflib line map (Appendix A, A1).
> Tracker: FOLLOWUPS `mr-fold-i-root-mode` (one `owed-to-build` line per
> item, each closed by its GREEN commit).
>
> **Sources for item (14)'s rows and for the journeys:**
> `design/agent-reports/fold-I-B6-trace-rows.md` (B6 §6, verbatim) and
> `design/agent-reports/fold-I-B6-journeys.md` (B6 §5, verbatim). Where a
> text is ~~struck~~, the "(B1: …)" or "re-pin" text after it supersedes
> it. The spec wins wherever these files differ from it.
>
> **Not verified by this plan** (stated once here, not hedged below):
> 1. Nothing was compiled or run except:
>    - `scripts/trace-quote-check.py`: 0 new, 193 allowlisted, 0 stale at `11b3cdde`;
>    - the letter-A scan in Appendix A7;
>    - greps.
>
>    Test counts are `#[test]` greps, not a nextest list.
> 2. B6 §1–§4 and B1 §3.5 are not on this machine.
> 3. The spec's root, mask, source and `TREZOR` vectors were not
>    recomputed. The spec records four independent runs, and FOLLOWUPS
>    `mr-root-vectors-second-run` is resolved.
> 4. The toolkit (`bg002h/mnemonic-toolkit`, `45-mr.md`) is not checked
>    out. FI-12 is scoped from the spec's "Manual" sentence only.
> 5. No proposed new signature was type-checked. The existing signatures
>    this plan quotes were read from the source at `11b3cdde`.

## 1. Facts checked at `11b3cdde` (do not re-derive)

| Fact | Where / how |
|---|---|
| Fold H's gate inputs exist: `SEAT_KEY_POINTER` (`error.rs:13`) and `SEAT_KEY_PROCEDURE` (`error.rs:18`), printed by `main.rs:46` (`after_help`) | grep (A2) |
| `fh_1_help_prints_the_procedure_word_for_word` (`crates/mr-cli/tests/fh_items.rs:515`) extracts the spec block from the line `  If a seat's key is in doubt` (L18129) up to the line starting `  The texts that end with <the seat-key pointer>` (L18237), and requires it in `mr --help` after `Commands:`. It also requires `help.trim_end().ends_with(want.trim_end())` (`fh_items.rs:546`), so fold H's block must currently be the **end** of the help | read |
| Item (12a)'s texts: in the spec, step 1's parenthesis (L18137–18138) and step 3's phrase (L18215); in the code, `error.rs:26` and `:104`. No TRACE row quotes either | grep (A2) |
| `ms-codec` is already a normal dependency of mr-codec and is vendored. `ms_codec::encode(tag: Tag, payload: &Payload) -> Result<String>` is at `vendor/ms-codec/src/encode.rs:16` and is used at `corpus_m10a.rs:103`. **No dependency change, no `cargo vendor` run** | read (A2) |
| `Header` (`header.rs:386`) derives `Debug, Clone, PartialEq, Eq` (L385), not `Default`. Of A8's 94 `Header {` hits: **14 full `mr_codec::Header` literals in 13 files**, 62 `..` updates (compile unchanged), 16 fn return types, 2 `md_codec::Header` literals (`card.rs:448`, `m6_payload.rs:266`, another struct), 2 declarations | A8 |
| Seat coverage of a K ≥ 2 card today: `SeatingCard::of` (`seating.rs:65`) takes `descriptor: card.descriptor().clone()` and `paths()` (`seating.rs:114`) resolves that descriptor only; `create/sibling.rs:521–534` builds a `SeatingCard` literal from `c.descriptor()` and takes `n = paths.len()`, then searches seats `(0..n)` (L248, L309, L328, L378); `history.rs:279–296` takes `paths` from `resolved_paths(card.descriptor())` but `n = card.seat_letters.len()`. With `descriptor()` as shape 0's, all three see n₀ seats, not m | read (RA2-I1, RB2-I3) |
| `verify.rs` reads shape-level fields of `card.header`: `policy_warnings(ev, &h.table)` (L607), the horizon/axis line (L629–631, `h.horizon`, `ev.axis()`), `own_wallet_line(h.own_wallet.as_deref())` (L637), and the `unneeded_consent_warning` loop over `&h.own_wallet` (L865–866), with `h = &card.header` (L601) and `ev = card.evaluator()` (L600) | grep (A2) |
| `Evaluator` already has a field named `shapes` (`eval.rs:380`, per slot). The chain is computed at `eval.rs:811`, `2 * (slots as u64 * e + s as u64)`, its only site. `index_limit_epoch` (`eval.rs:756`) is `(1 << 28) / slot_count − 1` | read |
| `Sink::secret_line(&mut self, t: &str)` (`out.rs:89`) has one caller (`common.rs:742`). The line readers are `common::ask` (`common.rs:2109`) and `ask_secret` (`:2135`); there is no reader that reads up to an empty line | read |
| The corpus drift gate `corpus_drift_gate` (`crates/mr-cli/tests/m1_cli.rs:73–108`) compares the **file set** of `tests/vectors` with a fresh `mr vectors --out` | read |
| Address-holding test files (9): `m15_offline.rs`; the snapshots `m11_golden__address_oh`, `m12_golden__export_oh_history` and `m12_golden__export_r21_seeds`; five `m3_*` corpus vectors. Only `m15_offline.rs` uses cards made by `create`. The m11/m12 fixtures come from `encode_card_strings` over a `Header` literal (`m11_common/mod.rs:273`, room 0), and the m3 vectors come from the evaluator. Two of the three snapshots also hold an `mr1` string and all three a set id or digest, which FI-1 moves (§3a) | A5 |
| `m15_offline.rs` `GOLDEN` (L421, checked at L649) pins receive and change addresses at index 0 for ten members. Two are at epoch 1: `owner-heir` `1:0` (L430; `--preset classic`, S = 17, L512–517) and `3of5-2heirs` `1:0` (L454; `classic --reorder-slot`, S = 18, L554–565). Its own chain check (L317) hard-codes `2 * (self.slots * e + s)`. All cards in it are made by `create` (L150, L673, L716) | read |
| Address-line parsers in the tests: `m14_common/mod.rs:544–555` `address_of` takes the last space-separated token of the line starting `address (`; `m15_offline.rs:245` strips the exact prefix `address ({kind}, index {index}): `; 16 more sites in 7 files pin `"address (receive|change, index N): …"` (`m11_address.rs` 7, `m13b_fold_r2.rs` 3, `jf8_pr64.rs` 2, `jf6_items.rs`, `jf7_importants.rs`, `jf7_spec59.rs`, `m11_cross.rs` 1 each; 14 of them the `index 0` receive form); `m12_export_history.rs:69` splits at the first `"): "`. `member (` lines are pinned by substring only (`has`, `contains`, `lines_with`, `starts_with`); none by whole-line equality. `current`'s `slot <s>: epoch <e>` lines are parsed by `m14_common/mod.rs:716` `epoch_of` (prefix, then digits) and pinned with a trailing `\n` at 6 sites (`m11_current.rs`, `jf_items.rs`) | grep (A9) |
| Seating reads of shape 0's descriptor beyond `paths`/`fingerprint`/`keyed_xpub`: `has_fingerprints` (`seating.rs:133`), `keyed` (L170, used by step (a0), "each seat the Pubkeys TLV keys", L2704–2706), `untied_possible_seats(&card.descriptor)` (L1530; `fn` at L745, `n = resolved_paths(d)?.len()`), `sorted_groups` (L949, L1091, L2365) and the stub reads (L2193, L2282, L4283) | grep (A9) |
| The flag regrouping breaks 10 existing `m4_header.rs` rows and 1 `m4_props.rs` row that hard-code flag constants or offsets (`FLAG_COUNT`, `flag::*`, `VB + <n>`, `flags()`), and moves the header bits of 37 `m4_*` vectors that hold no `mr1` string (of 38) | A10 |
| Letter-A 24-word phrases already in the repo (A7): 5 tails in m10a corpus vectors (`m10a_refuse_passphrase_letter.json`, `m10a_refuse_passphrase_twice.json`, `m10a_refuse_seed_count.json`) and 2 in the spec (the dice and pills roots). The spec's compressed roots (`abandon ×22 …`) are not found by a 24-word window | A7 |
| The five M15 signet cards (`agent-reports/SPENDTEST-m15-signet.md` L27–31): owner-heir `m15-dfa943`, 2of3-heir `m15-cb3a77`, Q13 pruned `m15-c44813`, Q13 two seats `m15-d9b678`, Q13 added wait `m15-b2ee03` | read |
| In the spec's item (14), `pr43_ms1_restore_note_language_placeholder` is at TRACE **L8139**, not L8089. `m11_fold_address_trailer_every_run` lives in `crates/mr-cli/tests/m13b_fold_r3.rs` | A3 |

**Item (1)–(14) code lines, `aed8ff0e` → `11b3cdde` (A1).**

Unmoved unless shown:
- `header.rs` 55–113, 386, 468, 666, 688, 781, 830–836
- `layout.rs` 114–136, 159, 230
- `identity.rs` 151, 179, 192
- `card.rs` 253, 427, 754, 884, 922, 964, 1348
- `guard.rs` 1006–1077, 1259, 1425, 1644, 2283, 2956
- mr-cli `address.rs:26`, `member.rs:42`, `current.rs:99`, `export.rs` 873, 1008, 1117
- `seating.rs:1936`
- `plates.rs` 858, 920, 987
- `seeds.rs:1408`
- `common.rs:2108` (the doc comment of `ask`, `fn` at 2109)
- `create.rs` 652–681, 665, 676, 890, 1093
- `kits.rs` 45, 590, 1193, 1520, 1636–1662, 2190–2198, 2272–2300, 2296–2330, 2338–2340, 2484–2488, 2492, 2518, 2998, 3039, 3126, 3862
- `handout.rs:1195` (in `spend_recipe`, `fn` at 1097)
- `corpus_m10a.rs:103`

**Moved** by fold H's build:
- mr-codec `upgrade.rs`: 384→**410**, 494→**520**
- `seating.rs`: 5219→**5243** (`create_letters`), 5372–5398→**5407–5433**, 5747→**5791** (`map_refusal`), 3215–3222→**3235–3242**, 4540–4610→**4560–4630**, 5228–5266→**5252–5290**
- `plates.rs`: 1524→**1586** (`seat_keys`), 2307→**2386** (`mint_command`), 1341–1362→**1400–~1421**. Fold H rewrote this block's tail, so where item (3) says "unchanged" it means unchanged from `11b3cdde`.
- mr-cli `main.rs`: 96–118→**99–121** (`enum Command`)
- `create.rs`: 1174→**1164**, 2414–2426→**2336–2348**, 3408–3528→**3330–3450** (in `run_numbered`, whose `fn` is at 1583)
- `error.rs`: 3907–3923→**4053–4069** (`seed_plate_disagree_text`)

## 2. Decisions

- **D1. One build PR.** Phases FI-0 … FI-11 are commits on
  `claude/fold-i-build`. Nothing merges to master before FI-10 (the pointer
  phase) is GREEN. This is how item (12)'s gate is met inside the build.
  O3 is ruled (coordinator, carrying the owner's "Go" brief): this PR
  carries the thirteen sections into spec §5c.
- **D2. Pointer placeholder** (controller ruling, R0 r1).
  - **What is built before FI-10.** Every text that root mode lists as
    ending with <the procedure pointer> (spec L14135–14144) is built
    **whole** from the phase that first prints it. In the exact position of
    the pointer, mid-sentence included, it carries
    `mr_codec::error::pointer_pending(p: Procedure) -> String`, which returns
    the token `POINTER_PENDING("NAME")`. The text on both sides of the
    pointer is therefore built and tested in full (for example, 7b's moved
    sentences after the root-plate note's first pointer).
  - **What FI-10 does.** FI-10 replaces every `pointer_pending` call with
    `procedure_pointer(p)` and deletes `pointer_pending`.
  - **How rows are written.** Rows build their expected text with the test
    helper `root_fixtures::ptr(p: &str) -> String`. Before FI-10 it returns
    `POINTER_PENDING("NAME")`; FI-10 changes it to the literal
    `see "NAME" in `mr --help``, which the test writes itself and never
    reads from `src`.
  - **The listed rows.** Each row whose expected text contains a pointer
    (marked **[ptr]** below) is listed in `root_fixtures::POINTER_ROWS:
    &[&str]`. Each such row asserts the whole text through
    `root_fixtures::assert_text(out: &str, want: &str)`.
  - **The gates FI-10 adds.**
    - `fi_no_text_holds_the_pointer_placeholder`: scans `crates/*/src` for
      `POINTER_PENDING` / `pointer_pending`, and every journey output for
      `POINTER_PENDING`.
    - `fi_pointer_rows_all_assert_the_full_pointer`: reads the test
      sources, finds each `POINTER_ROWS` fn by name, and fails when the fn
      is missing, its body does not call both `ptr(` and `assert_text(`,
      or a [ptr] row in this plan is missing from `POINTER_ROWS` (the list
      is compared with Appendix A6's [ptr] count).
  - **The root-refusal tail** is `error::ROOT_REFUSAL_TAIL_HEAD` plus
    `pointer_pending(Procedure::WhenCreateRefusesARoot)`.
  - **The three non-root texts the gate holds** are built in FI-10 only:
    item (8), item (11), and T22's seed form.
- **D3. Card model** (controller ruling 1, binding item (13)).
  - **Shape 0 on `Header`.** `Header` keeps every existing field unchanged
    in name and type (`axis`, `units`, `slots`, `table`, `own_wallet`, …)
    as **shape 0's**.
  - **New fields.** It gains `more_shapes: Vec<ShapeHeader>` (shapes
    k ≥ 1, each with its fields a–l) and `room: u16`. Empty and 0 are the
    one-shape, no-room values. `S_total` is the method
    `Header::s_total(&self) -> u16` (Σ S_k + room). `decode_form` reads
    S_total from the wire and refuses `S_total < Σ S_k` (canonical rule 2).
  - **Card accessors.** `Card` keeps `evaluator()`, `descriptor()` and
    `payload` as shape 0's, and gains `shape_count()` and
    `shape(k) -> CardShape<'_>`. `CardShape` has `evaluator()`,
    `descriptor()`, `table()`, `own_wallet()`, `display_id()`. The name is
    never `Shape`, which collides with `eval.rs:380`.
  - **Card-seat view** (O5, built in FI-1; it lives in mr-codec
    `card.rs` beside `Card`, so both crates reach it).
    `pub struct CardSeats { pub paths: Vec<OriginPath>, pub
    fingerprints: Vec<Option<Fingerprint>>, pub xpubs: Vec<Option<Xpub>>,
    pub untied: BTreeSet<u8> }`, one entry per card seat 0 … m−1.
    - **K = 1** (RA3-I1, controller ruling): `CardSeats::of_descriptor(d:
      &Descriptor) -> Result<CardSeats, Error>` over shape 0, i.e.
      `resolved_paths(d)` (`card.rs:616`), its Fingerprints and Pubkeys
      TLVs and `untied_possible_seats(d)` (`seating.rs:745`): today's
      values, convention or not (an `upgrade` card with explicit BIP 48
      paths included).
    - **K ≥ 2** ("Shapes need the path convention", L10036): each card
      seat's path is `card::convention_path(seat: u8, round: u32,
      network: Network) -> Result<OriginPath, Error>` (`card.rs:253`);
      its fingerprint and xpub are the TLV entry of any shape that uses
      it (canonical rule 11 makes them equal), merged over every shape:
      the union of the shapes' seats; `untied` is the union of each
      shape's `untied_possible_seats` mapped to card seats.
    - `Card` stores it, computed once in `decode_card_bits` (`card.rs:964`)
      after decoding: `pub fn card_seats(&self) -> &CardSeats` (infallible,
      so `SeatingCard::of(card: &Card, network: Network) -> SeatingCard`
      at `seating.rs:65` stays infallible, as its callers `common.rs:577`
      and `history.rs:285` expect).
    - `SeatingCard` (`seating.rs:37`) gains `pub seats: CardSeats`,
      filled by `of`. Every shape-0 read in seating goes through it
      (RB3-I2): `paths()` (L114), `fingerprint(i)`, `keyed_xpub(i)`,
      `has_fingerprints()` (L133, any fingerprint in `seats`), `keyed()`
      (L170, from `seats.xpubs`, so step (a0) at L2704–2706 seats and
      confirms every keyed card seat), and the L1530 call (from
      `seats.untied`). `sorted_groups` (L949, L1091, L2365) and the stub
      reads (L2193, L2282, L4283) become per shape in FI-5.
    - `CardSeats`, `card_seats()` and the `seats` field land in FI-1a
      with the K = 1 values (so the guard rows pass at RED); the K ≥ 2
      branch lands in GREEN. Its 3 full `SeatingCard` literals
      (`sibling.rs:521`, `corpus_m10a.rs:1482`, `seating.rs:102`; A8)
      get the field in FI-1a.
  - **Files that stay unchanged** (O5): `hot.rs` and `exit_codes.rs`
    compile unchanged and stay byte-identical. `create/sibling.rs`
    (L517–534: `SeatingCard::of(c, network)` for a card in place of the
    literal; the md1 branch keeps its literal with
    `seats: CardSeats::of_descriptor(&d)?`) and `history.rs` (L279–296:
    `card.card_seats()` for paths and fingerprints) change in FI-1,
    a ruled deviation like D3a's (O5: owner, 2026-10-07 23:56 UTC,
    "Check every seat"). One-shape output is byte-unchanged (guard row).
- **D3a. `verify` warns per shape** (owner ruling, 2026-10-07 23:34 UTC,
  decision card "Warn per shape"; it deviates from spec item (13) for
  `verify.rs` only).
  - On a K ≥ 2 card, `verify` runs these over every shape through
    `card.shape(k)`, k = 0 … K−1:
    - `policy_warnings` (L607);
    - the horizon/axis line (L629–631, printed once: "an axis" if any
      shape has one);
    - `own_wallet_line` (L637);
    - the `unneeded_consent_warning` loop (L865–866).
  - On a K = 1 card the output is byte-unchanged.
  - Built in FI-4 (shapes in the verbs). The four call sites read the
    shape through one local loop `for k in 0..card.shape_count()` over
    `card.shape(k)?`, so the K = 1 path is the same code with k = 0.
  - The spec erratum is owed: FOLLOWUPS `mr-verify-per-shape-erratum`,
    status `owed-to-spec` (item (13)'s "verify.rs unchanged" becomes
    "verify warns per shape"). It is written in FI-11, for the spec thread
    after the build.
- **D4. Independent identity vectors** (controller ruling 5).
  - **The script.** `scripts/fold-i-identity.py` (stdlib only) writes
    `crates/mr-codec/tests/vectors/fold_i_identity.json` (committed).
    - Inputs, written in the script: the header field values of seven
      named cards, and each shape's `P_k` as hex. `P_k` comes from md-codec's
      encoder, which fold I does not change; the script states where each
      hex came from.
    - The seven cards: (1) an `upgrade` card, K = 1, room 0, with the
      path convention; (2) an `upgrade` card, K = 1, room 0, from a BIP 48
      md1 (explicit paths, flag clear); (3) J1's card (`create`, K = 1,
      room 16); (4) J4's (K = 2); (5) J3's (K = 3); and the two `m15_offline.rs`
      cards whose epoch-1 rows move, (6) `owner-heir` (S = 17, room 16:
      chain of (1, 0) = 2·(33·1 + 0) = 66, was 34) and (7) `3of5-2heirs`
      (S = 18: 2·(34·1 + 0) = 68, was 36).
    - Outputs: each card's header bits, set id, digest, each shape's
      display id, and the chain index of each (card, shape, e, s) that
      FI-1 pins (§3 FI-1).
    - It re-encodes the header from the spec's grammar (L10044–10055,
      L10070–10081) and hashes per L10114–10125.
  - **The checks.**
    - The codec row `fi_card_identity_matches_independent_script` compares
      the build's values for each listed card with the JSON.
    - The phase gate runs `python3 scripts/fold-i-identity.py --check`,
      which regenerates the JSON and diffs it against the committed file.
  - **The drift gate.** `corpus_drift_gate` exempts the one name
    `fold_i_identity.json` from its file-set comparison
    (`m1_cli.rs:96–100`; the file is not written by `mr vectors`). The
    regenerated corpus is never evidence on its own.
- **D5. Chain base** `bip85::ROOT_CHAIN_BASE: u32 = 270_028` and
  `ROOT_WINDOW: u32 = 4096`. Coin 0 is mainnet; coin 1 is signet, testnet
  and regtest.
- **D6. The procedures in the spec and `mr --help`** (owner ruling
  2026-10-07 23:31 UTC, decision card "Clean them").
  - **Where.** FI-10 copies sections 1–13 of
    `design/PROCEDURES_refugium_root_mode.md` (L103–L1007) into spec §5c as
    one bullet right after fold H's procedure block, before `### 5d`
    (L18334). Each section is indented two spaces, as fold H's is, and its
    heading line is the bare section name. Subsections 5.1–5.4 keep their
    own heading lines.
  - **What is cleaned, in the spec copy and in `mr --help`.**
    - The "Pointed to by:" lines (13) and the owner stamps (2) are dropped.
    - Each `§N` cross-reference is written as that section's name in
      quotes.
    - A T-number is kept only where the text quotes a printed message.
  - **The procedures doc.** It is kept in step in the same commit if the
    spec calls the copies word for word. FOLLOWUPS
    `mr-root-procedures-doc` records the ruling (the manual matches).
  - **`mr --help`.** `after_help` becomes `SEAT_KEY_PROCEDURE`, a blank
    line, then the thirteen sections from one held constant,
    `mr_codec::error::ROOT_PROCEDURES: [(&str, &str); 13]` (name, body).
  - **The no-`mr` sheet** is section 9's heading line plus its body, from
    that constant.
- **D7. Helpers.**
  - `mr_codec::error::Procedure` is a closed enum with 13 variants, in the
    spec's L14115 order, and lands in FI-3.
  - `procedure_pointer(p: Procedure) -> String` lands in FI-10.
  - The root-plate note's second pointer is its own constant (L14130).
  - One constant each is shared by every site that prints it: the destroy
    line (`error::DESTROY_LINE_BODY`), the T8 line, the history-off line,
    the wipe line, the default label and the plain label.
- **D8. The `create` room default lands in FI-1** (controller ruling 2).
  - `create` writes room 16 and the shape table from FI-1; `upgrade`
    writes 0. The `--room n` flag comes in FI-4.
  - Every re-pin (D4 literals, snapshots, corpus) therefore happens once,
    in FI-1.
  - Epoch-0 members never move: base₀ = 0, so c = 2s.
- **D9. Shape names in the output** (RA3-I2, RA4-I1, RA4-I2; controller
  ruling, three distinct rules, all built in FI-4; Core rows run at FI-4,
  §7 step 9).
  - **(a) Command lines** (L10040–10041, widened by RA4-I2): on a K ≥ 2
    card, every runnable `mr member|address|current|units …` command line
    that **any** verb prints for a shape-k member carries ` --shape <k>`,
    so re-running it gives shape k's member.
    - **Runnable command** (RB5-I3): a printed line, or a backticked span
      in one, that begins `mr member `, `mr address `, `mr current ` or
      `mr units ` (after any indentation or `(n) ` step marker) and whose
      next token is a card string (`mr1…`) or a card placeholder
      (`MR1_CARD`, `guard::CARD_PLACEHOLDER`). A verb named mid-sentence
      (`` `mr member` with … ``) is prose.
    - **The printers** (A11): mr-cli `member.rs:503` (the spend recipe's
      `call.head`, printed twice, `handout.rs:1129` and `:1203`),
      `export.rs:2654` and `:2774` (the spend lines, one per member,
      seating and shape), `create/policy.rs:212` (`create`'s `mr current`
      line, one per shape on K ≥ 2); mr-codec `handout.rs:1394`
      (`current_command`, reached through `deadline_current_line`,
      `handout.rs:214`, from `address.rs:188` and `member.rs:192`, and per
      row at `handout.rs:1457`).
    - **Not printers** (RA5-N1): `create/uprun.rs:814–820` print only for
      `upgrade`, whose card is K = 1 under this plan (no `--shapes` on
      `upgrade`; RB5-M1, §10); `plates.rs:966–968` is `stub_advice`'s
      prose; the kit sheets (`kits.rs`) hold no runnable command at HEAD
      (`kits.rs:2724` is prose).
    - **Prose that leads to a run** (RA5-M4): `DEADLINE_SPEND`
      (`handout.rs:202`), printed by a hand-out refused for its deadline,
      says on a K ≥ 2 card "run `mr member` with `--for-spend` and
      `--shape <k>`", k the refused run's shape; on K = 1 it is unchanged.
    - If the spec's L10041 wording ("`create` or a kit sheet") is to stay
      narrower, the spec thread gets the gap (§10).
    - **Export's spend-line headers** (RA5-M2): on a K ≥ 2 card the tag of
      `spend line of [card <d8>]` / `[card <d8>, seating <n>]`
      (mr-cli `export.rs:1218–1222`; codec `spend_header_for`,
      `export.rs:401`) gains `, shape <k> (id <x>)`, and `SPEND_LINE_HOW`
      (codec `export.rs:366`) reads "of that member's card, shape (and
      seating)" on such a card, so an heir picks the line by card and
      shape. K = 1 output is unchanged.
  - **(b) Verb output on K ≥ 2, human-readable lines only** (L10153–10155,
    RA4-I1): every human-readable stdout line of `member`, `address`,
    `current` and `units` on a K ≥ 2 card names its shape: a line that
    does not already carry `shape <k> (id <x>)` (c) begins `shape <k>: `.
    **Machine-readable stdout stays bare** (A11 enumerates it):
    `member --for-spend`'s `importdescriptors` JSON (`member.rs:323–328`);
    `member --as descriptor`'s `receive: <desc>`/`change: <desc>` lines
    (L330–331); `member --as md1`'s indented md1 strings and its `md`
    command lines (L338, L343; its `md1 card:` heading at L337 stays
    bare too); `member --as policy`'s `policy template:`
    and `policy key @<i>:` lines (L447–449; its heading at L446 stays
    bare too); the `address` line itself
    (it carries (c)). For these the shape is named by the block's heading
    line on stdout (`member (…)…; shape <k> (id <x>)`), or, for
    `--for-spend` (stdout is the JSON alone), by a stderr line
    `shape <k> (id <x>)`. On K = 1 no `shape <k>: ` prefix is printed.
  - **(c) Display id on every card** (L10125; owner ruling 2026-10-08
    00:11 UTC, decision card "Every card": "shape k (id …)" beside every
    address, member and block on every card, K = 1 included, the address
    kept as the last token; no erratum). Forms:
    - `address (receive|change, index <i>, shape <k> (id <x>)): <addr>`:
      the id inside the parenthesis, the address the last token;
    - `member (<e>, <s>)…` lines (the heading of every member, address
      and export block, `[card …]` form included) end with
      `; shape <k> (id <x>)`;
    - `member --for-spend`: the stderr line `shape <k> (id <x>)` (b);
    - `current` prints one `shape <k> (id <x>)` line right after its
      `tip = …` line (present in every `current` run), so on K = 1 its
      `slot …` lines stay byte-unchanged (on K ≥ 2 they take (b)'s
      prefix);
    - `units` given a card prints one `shape <k> (id <x>)` line first;
      given a template or md1 it has no card and prints none;
    - `decode` prints one `shape <k> (id <x>)` heading per shape block;
    - the checklist's signer-screen line takes the spec's form (FI-8).
  - **Parsers and pins that change** (FI-4): `m15_offline.rs:245`'s
    prefix (to `address ({kind}, index {index}, shape 0 (id `, then the
    text after `): `); the 16 address-prefix sites in 7 files (§1, A9;
    `m11_address.rs:530`'s `starts_with` is one of them). **Stay valid:**
    `m14_common/mod.rs:544–555` (last token), `m12_export_history.rs:69`
    (`split_once("): ")` finds the second `)` of `(id <x>))`), the `lacks`
    pins, every `member (` substring pin, `epoch_of` and the 6 `\n`-ended
    `slot … epoch` pins. The moved snapshots are §3a's FI-4 row.
- **D10. Pre-fold letter-A test seeds** (controller ruling 7). The 5 tails
  in m10a corpus vectors (A7) are public and are listed in
  `PUBLISHED_TEST_TAILS`, each with a comment naming its vector file
  (RA2-M5: a widening of the spec's list, §10).
- **D11. RED compiles** (controller ruling 4). Every RED commit adds the
  phase's new API as stubs (`todo!()` bodies, minimal types, new struct
  fields), so the one test binary per crate compiles. The RED evidence is
  the phase's rows run by exact name and failing, with the count quoted
  (guard rows that pass at RED are named, A6).

## 3. Phases

**Per-phase discipline (controller rulings 4, 9, 10):**
- Commit order: an optional mechanical commit, then RED (stubs plus rows
  plus the phase's TRACE rows, phase `FI-n`; the stubs compile), then
  GREEN.
- A phase that re-quotes a TRACE row fixes the quote **and** drops its
  allowlist entry in the same commit.
- Close with §7's gate. **No per-phase review** (owner, 2026-10-08 01:41
  UTC, verbatim: "Skip the per phase review and do the whole diff
  review"): one independent adversarial whole-diff review over the whole
  build after the last code phase (FI-11 step 6), to 0 Critical / 0
  Important.
- One implementer; worktree off `/tmp`.
- A new test file gets a `#[path]` line in its crate's `tests/all.rs`.

**Row marks:**
- `(K)` is TRACE's Kind (D P W O F V A).
- **[ptr]** marks a row whose expected text contains a pointer (D2).
- **(guard)** marks a row that passes at RED by design.

### 3a. Which phase moves which pinned value (RB2-I1)

Every snapshot and test source that prints a set id, digest, card
string, address, chain, `member` line, or a text this fold rewrites, by
the phase whose change moves it (commands A9). A file in two columns is
re-pinned in each, for that column's values only. Nothing that prints a
value the spec changes is called unchanged.

| Phase | What moves | Snapshots (`crates/mr-cli/tests/snapshots/`, 46) | Test sources |
|---|---|---|---|
| FI-1 | header bits (flag regrouping), set id, digest, `[card <8 hex>]`, `mr1` strings of every card; chain and addresses of `create` cards at e ≥ 1 only | the **28** holding `set id`, `digest` or an `mr1` string (the 3 address snapshots among them: their address lines do not move in FI-1) | `m4_header.rs` and `m4_props.rs` (the 11 rows of FI-1's "Re-quoted (layout)" list, A10); the oracles `corpus_m4.rs` (`B::start` L69–77 and its 26 raw vectors: builders L209–345, `raw(` entries L405–609), `m4_common/mod.rs` (`Raw::flags` L216, `Raw::bits` L237), `m7_common/mod.rs` (`CLEARED_FLAGS` L42, `scan_header` L134, `set_id_header` L288) and `corpus_m5.rs` (L205, L242), with their consumers (A10b, pass unchanged once the oracles follow); the **37** `m4_*` vectors without an `mr1` string (header bits, regenerated, A10); the **11** with an `mr1` literal (A5); the **4** with `[card <8 hex>]` (`jf2_items.rs`, `jf4_items.rs`, codec `pr44_build.rs`, `pr48_build.rs`); the **17** with a 16-hex literal (A9; the RED commit classifies each literal as a computed id, re-pinned, or an input id, unchanged, and lists it); `m15_offline.rs` (2 `GOLDEN` rows and L317); the **127** corpus vectors with an `mr1` string, regenerated and checked by D4 |
| FI-4 | D9 (c) on every card: the id inside `address (…)`, at the end of `member` lines, as `current`'s and `decode`'s headings; "to this set" → "to this shape" | the **23** holding a `member (e, s)` line (`address_oh` among them, also for its address line); the **6** `current_*`; the **2** `decode` (`m11_golden__decode_oh_shift`, `gs__decode_marked_out`); the **2** holding "to this set, check" | the 16 address-prefix sites in 7 files and `m15_offline.rs:245` (D9); `m11_address.rs` ("to this set"); every other of the **29** `member (`/`address (` sources keeps passing (substring pins) |
| FI-8 | the signer-screen line (`SIGNER_CHECK`, `create.rs:3463`) in its per-shape form | the **12** holding "register the policy on a signer" | `jf6_items.rs`, `m13a_create_close.rs` |
| FI-9 | `MS1_RESTORE_NOTE`; recipe step (4) | the **12** holding "never its ms1 string"; the **2** holding the recipe | `jf4_items.rs`, `jf6_items.rs`, `m13a_create_seeds.rs`, `pr38_kit_notes.rs`, codec `m10a_kits.rs`; recipe: `jf4_items.rs` |
| FI-10 | the seed rehearsal line (every kit with an ms1 plate other than a root plate); T22's seed form (runs with `--passphrase N=`) | the same **12** as FI-9's note (each a kit with an ms1 plate) | FI-9's five sources, and every source the FI-10 RED run shows comparing a whole kit-notes text or a `--passphrase` run's stderr (listed in the FI-10 RED commit) |
| none | — | the **11** that hold none of these values (A9's "none" set, 17, less the 6 `current_*` that move in FI-4: 2 `address_hot_*` refusals, `units_three`, 4 `m13a_fold_r5__*_units`, and 4 stderr-only) | the 4 sources pinning a chain at e ≥ 1 (`jf4_items.rs`, `m12_export_scan.rs`, `m14_regtest.rs`, `pr44_build.rs`) use room-0 `Fx` cards and do not move; the 5 `m3_*` address vectors come from the evaluator |

### FI-0 Recon (no code)

1. Re-check the spec head (`11b3cdde`) and the baseline (`Cargo.toml`
   pins).
2. Run the full suite once (`cargo nextest run --locked > fi0.log`) and
   quote the total.
3. Re-run A5, A7 and A8 and record their counts.

### FI-1 Card layout, identity, room default — item (1)

**Mechanical commit FI-1a** (before RED):
- Add to `struct Header` itself (`header.rs:386`) the fields
  `more_shapes: Vec<ShapeHeader>` and `room: u16`, and a minimal
  `pub struct ShapeHeader` (its fields as below); add `CardSeats` and
  `SeatingCard`'s `seats` field (D3) with `of` filling it from shape 0
  (the same values as today).
- Add `more_shapes: Vec::new(), room: 0` to exactly the **14 full
  `mr_codec::Header` literals in 13 files** A8 lists (`create.rs:2470`,
  `m11_common/mod.rs:255`, `corpus_m4.rs:110`, `:359`, `corpus_m5.rs:133`,
  `corpus_m6.rs:187`, `header.rs:999`, `m13b_upgrade.rs:27`,
  `m4_common/mod.rs:347`, `m4_header.rs:134`, `m4_props.rs:257`,
  `m5_fold.rs:26`, `m5_props.rs:143`, `m5_rows.rs:51`). The 62 `..`
  updates, the 16 return types and the 2 `md_codec::Header` literals are
  untouched. Add `seats` to the 3 `SeatingCard` literals A8 lists.
- No assertion changes. The full suite passes at FI-0's count, with zero
  corpus or snapshot drift.

**Files.**
- mr-codec `header.rs`:
  - flags at 55–113, regrouped into 8 card flags and 6 shape flags;
  - `Header` at 386 gains `more_shapes`, `room` and `s_total()`;
  - `encode` 468, `encode_set_id_form` 666, `SET_ID_CLEARED_FLAGS` 688,
    `decode_form` 781;
  - **830–836 unchanged**.
- `layout.rs`: 114–136 and 230 unchanged; `SHAPE_ID_TAG = b"mr1/shape"`
  and the widths of K, S_total and n_k added beside 159.
- `identity.rs`: 151, 179 and 192 run over every shape; `shape_display_id`
  is new.
- `card.rs`: 253, 427, 754 (`Card` with `shape_count`, `shape`), 884, 922,
  964 and 1348 (P_0 ‖ … ‖ P_{K−1}, canonical rules 1–11, text 30).
- `chunked.rs`: multi-payload framing.
- `upgrade.rs`: 282, 410, 520 (room 0).
- `eval.rs`: 811 becomes `2·(S_total·e + base_k + s)`; 756 runs over
  S_total.
- mr-cli `create.rs`: room 16 default (the literal at 2470).
- mr-codec `card.rs` beside `resolved_paths` (L616), and 964 (`CardSeats`, `of_descriptor`,
  `card_seats()` stored at decode); `seating.rs` 37–180
  (`SeatingCard`, `of`, `paths`, `fingerprint`, `keyed_xpub`,
  `has_fingerprints`, `keyed` over `CardSeats`) and L1530, `history.rs` 279–296 and
  mr-cli `create/sibling.rs` 517–534 (O5, D3).
- `crates/mr-cli/tests/m15_offline.rs`: L317 becomes
  `2 * ((self.slots + 16) * e + s)` for its `create` cards, the 16
  written in the test (not read from `mr`); the two `GOLDEN` rows (below).
- `corpus_m7.rs`, `corpus_m10a.rs` recomputed (regenerated by `mr vectors --out`, checked by D4); `corpus_m4.rs`'s raw-header builder and its 26 hand-laid raw vectors are **rewritten**, not recomputed (below, "Old-layout oracles").
- New: `scripts/fold-i-identity.py` and
  `crates/mr-codec/tests/vectors/fold_i_identity.json` (D4).
- `m1_cli.rs:96–100` gets the drift-gate exemption.

**Signatures.**
- New: `pub struct ShapeHeader { pub axis: EpochAxis, pub units: u8, pub slots: u8, pub table: SlotTable, pub own_wallet: Option<Vec<OwnMark>>, pub n: u8, pub mapping: Vec<u8> }`.
- New: `impl Header { pub fn s_total(&self) -> u16 }`.
- New: `pub fn shape_display_id(h: &Header, k: usize, p: &BitRun) -> Result<[u8; 4], Error>`.
- New: `pub fn set_id_shapes(h: &Header, rows: &dyn RowCodec, ps: &[BitRun]) -> Result<SetId, Error>`.
- New: `pub fn encode_card_shapes(header: &Header, ds: &[md_codec::Descriptor], network: Network) -> Result<Vec<String>, Error>`.
- New: `impl Card { pub fn shape_count(&self) -> usize; pub fn shape(&self, k: usize) -> Result<CardShape<'_>, Error>; pub fn card_seats(&self) -> &CardSeats }`.
- New: `pub struct CardSeats { pub paths: Vec<OriginPath>, pub fingerprints: Vec<Option<Fingerprint>>, pub xpubs: Vec<Option<Xpub>>, pub untied: BTreeSet<u8> }` and `impl CardSeats { pub fn of_descriptor(d: &Descriptor) -> Result<CardSeats, Error> }`.
- Kept: `SeatingCard::of(card: &Card, network: Network) -> SeatingCard` (`seating.rs:65`).
- Kept: `identity::set_id(h: &Header, rows: &dyn RowCodec, p: &BitRun) -> Result<SetId, Error>`.
- Kept: `chunked::encode_card_strings(header: &Header, d: &md_codec::Descriptor, network: Network) -> Result<Vec<String>, Error>`.

**Addresses** (the rule is per line, not per file; §3a lists the files).
- In every file of §3a, no `address (…)` line, no `tb1…`/`bc1…`/`bcrt1…`
  value, no `receive:`/`change:` descriptor and no `chain <c>` value
  changes, except the two `GOLDEN` rows below; a drift in any is a FAIL.
  `set id`, `card digest`, `[card <8 hex>]` and `mr1…` values are
  re-pinned (§3a, FI-1 column).
- In `m15_offline.rs` `GOLDEN`, exactly two rows move: `owner-heir` `1:0`
  and `3of5-2heirs` `1:0` (receive and change).
  - Why: these are `create` cards at epoch 1, where c goes from 2·S to
    2·(S+16).
  - Their new values are re-pinned only from:
    - the script's chain index;
    - an address the row derives itself with rust-miniscript from a
      descriptor the test writes with `/<c;c+1>/*` (not from `mr`'s
      output).
  - Each new index is quoted in the commit.
- Every other `GOLDEN` row is unchanged (epoch 0).
- The Core rows run on the owner's machine or in CI at FI-1 close (§7).

**RED rows** (codec `crates/mr-codec/tests/fi1_layout.rs`; CLI
`crates/mr-cli/tests/fi1_cards.rs`):
- `fi_card_header_eight_card_flags_and_shape_block_fields` (A): §3 L10044–10055, L10070–10081
- `fi_card_upgrade_room_0_writes_no_shape_table` (A): L10092–10094
- `fi_card_create_k1_writes_shape_table_with_room_16` (A): L10034–10035, L10092
- `fi_card_header_shape0_fields_equal_the_shape_view` (A): D3
- `fi_card_canon_1_successor_addendum_floor_refused` (D): L10091–10092
- `fi_card_canon_2_shape_table_flag_noncanonical_refused` (D): L10092–10094
- `fi_card_canon_3_identity_seat_map_written_refused` (D): L10094
- `fi_card_canon_4_mapping_duplicates_n_and_sortedmulti_order_refused` (D): L10095–10097
- `fi_card_canon_5_unused_or_out_of_range_card_seat_refused` (D): L10097–10098
- `fi_card_canon_6_total_bits_and_nonminimal_varint_refused` (D): L10098–10099
- `fi_card_canon_8_hot_seat_in_two_shapes_refused` (D): L10100
- `fi_card_canon_9_tap_branch_order_refused` (D): L10101–10105
- `fi_card_canon_10_equal_shape_blocks_refused` (D): L10105
- `fi_card_canon_11_tlv_entry_text_30` (D): L10106–10110
- `fi_card_m_from_all_shapes_over_16_refused` (D): L10085
- `fi_card_per_shape_p_cap_20480` (D): L10087
- `fi_card_identity_matches_independent_script` (V): L10115, L10120, L10121 (D4: set id, digest, display ids and chain indexes of the seven cards)
- `fi_card_version_stays_0_other_values_refused` (D): L10060–10070 (guard)
- `fi_card_chain_formula_s_total` (A): §3 L10031, §5 L12251
- `fi_card_room_slots_and_last_epoch` (A): L10033
- `fi_card_epoch0_addresses_unchanged` (A): L10140–10142 (guard). It parses the address and chain values out of the outputs (every `GOLDEN` row at e = 0, and the runs behind the three address snapshots) and compares them with literals copied from HEAD; it never compares snapshot files
- `fi_card_card_seats_equal_shape_0_on_one_shape_cards` (A): D3 (guard). Over a convention card and the BIP 48 `upgrade` card (D4 card 2): `card_seats()` equals `CardSeats::of_descriptor(card.descriptor())`
- `fi_card_create_epoch1_chain_moves_by_room` (A): L10034, L12251 (the two moved `GOLDEN` rows, against the script's index)
- `fi_card_shape_k_payload_bits_handed_to_md_codec` (A): L10082
- `fi_card_verify_checks_seats_only_shapes_1_and_2_use` (P): L10026 (O5). A K = 3 card built in the test by `encode_card_shapes`, seat @2 used only by shape 1 and seat @3 only by shape 2: `verify --keys` with every seat's record exits 0 with lines beginning `record 3 → seat @2` and `record 4 → seat @3`; with @2's (then @3's) record from other words, exits 1 naming that seat
- `fi_card_sibling_card_seat_only_shape_1_uses` (P): L10026 (O5). `create --sibling` that card with a key at seat @2's path: exit 0, no "which is no seat's origin path" text; a key at a path no seat has: exit 1 with that text
- `fi_card_sibling_card_seat_only_shape_2_uses` (P): L10026 (O5). The same at seat @3
- `fi_card_hot_history_seat_only_shape_1_uses` (P): L10026 (O5). The card as `--bundle-card` to a `--hot-child` run: its `HistoryCard` holds m paths and fingerprints; the hot search counts seat @2's letter as taken
- `fi_card_hot_history_seat_only_shape_2_uses` (P): L10026 (O5). The same for seat @3
- `fi_card_sibling_and_history_one_shape_output_unchanged` (O): O5 (guard). A K = 1 convention card and the BIP 48 `upgrade` card (D4 card 2), each as `--sibling` and as `--bundle-card`: stdout and stderr byte-identical to HEAD's, copied as literals (ids masked: they move in FI-1)

**Re-quoted** (quote, expectation, allowlist entry in the same commit):
- `m13a_create_one_card_per_keyset`: TRACE L569 → §4 L12147 "One `mr1` card per seed set"; its entry is dropped.
- `m7_id_setid_preimage` (L493)
- `m7_id_digest` (L498)
- `m4_hdr_slots_gt32_refused` (L568)
- `m3_eval_s_range` (L580)
- `m3_eval_branch_formula` (L581)
- `m7_id_setid_preimage_no_pad` (L1755)

**Re-quoted (layout)** (RB3-I1; quotes re-anchored to §3 L10044–10094, expectations rewritten to the new grammar in FI-1 GREEN, each row's allowlist state handled in its commit; none has an entry today). Found by A10; the FI-1 RED run lists any further `m4_*` failure in its commit:
- `m4_hdr_field_order` (TRACE L338): the order of L10048–10057 (version, 8 card flags, horizon, K/S_total, shape blocks, m and seat map, bundle list, purpose number, rounds)
- `m4_hdr_flag_bit11_position` (TRACE L339): seat=letter is card flag bit 7 (L10051); `CARD_FLAG_COUNT == 8`, `SHAPE_FLAG_COUNT == 6` replace `FLAG_COUNT == 12`
- `m4_hdr_horizon_field` (TRACE L343): the horizon field right after the 8 card flags, then the floor flag
- `m4_hdr_time_fields_u32` (TRACE L355): delta_seconds and anchor_time inside shape block 0, fields (c) and (e)
- `m4_hdr_reserved_successor_flag` (TRACE L368): successor is card flag bit 1; canonical rule 1 (L10091) refuses it, with the addendum flag
- `m4_hdr_reserved_floor_flag` (TRACE L369): the floor flag after the horizon field; rule 1
- `m4_hdr_writer_reserved_zero` (TRACE L370): successor, addendum and floor written 0
- `m4_hdr_rounds_without_convention_refused` (TRACE L442): rounds is card flag bit 6
- `m4_hdr_writer_identity_flag` (TRACE L705): seat=letter card flag bit 7
- `m4_hdr_vec_u_raw_16_0_17` (TRACE L1725): U is shape block field (f)
- `m4_hdr_prop_roundtrip` (no TRACE row): `flags()` becomes `card_flags()` and per-shape `shape_flags()`

**Old-layout oracles** (RB4-I1). Rewritten in FI-1 GREEN **from the spec
text (L10048–10087), never copied from the new `header.rs`**, so they stay
independent checks:
- `crates/mr-codec/tests/m4_common/mod.rs`: `Raw::flags` (L216,
  `-> [bool; 12]`) becomes the 8 card flags plus shape block 0's 6 shape
  flags; `Raw::bits` (L237; flag loop L240, L287) writes version, card
  flags, horizon + floor, K/S_total when the shape-table flag is set,
  shape block 0's fields (a)–(i), then m/seat map, bundle list, purpose
  number and rounds; `force_flags` indices follow.
- `crates/mr-codec/tests/m7_common/mod.rs`: `CLEARED_FLAGS` (L42, today
  `[4, 7, 8, 11]`) becomes the set-id form's cleared card flags (horizon,
  bundle, seat=letter) plus each shape's own-wallet flag; `HeaderScan.flags`
  (L127), `scan_header` (L134, `[false; 12]` at L138) and `set_id_header`
  (L288, L294) follow the new grammar.
- mr-codec `src/corpus_m4.rs` (RB5-I1), **first**, since `corpus_m5.rs`
  imports `B` (`corpus_m5.rs:21`): `B::start` (L69–77, "Version and the
  twelve flags", today reading `header::FLAG_COUNT` from the code under
  test) becomes a builder of the spec grammar written from the spec text
  (version, the 8 card flags, then shape block 0's 6 shape flags in their
  place after horizon + floor and K/S_total), with its own flag positions
  (no `header::flag::*`); its 26 raw vectors (builders L209–345, one
  each: 25 `B::start` and the `truncated` `B::default` at L342; `raw(`
  entries L405–609; `grep -cE '^\s+raw\($'` → 26) are
  re-laid in the new field order, each still refused for the reason its
  name gives.
- mr-codec `src/corpus_m5.rs`: `rows_prefix` (L205) and the vector at
  L242 (`B::start(V, &[header::flag::SEAT_LETTER])`) build their raw
  headers in the new layout; their refusal outcomes regenerate.
- Consumers expected to **pass unchanged once the oracles follow**
  (A10b: 79 direct callers of `pin`, `refused`, `raw_rows`,
  `header_bits`, `oracle`, `scan_header`, `set_id_header` or `Raw {`;
  RB4-I1 counted ~90 with transitive helpers): `m4_header.rs` 46 (the 10
  re-quoted rows among them), `m5_rows.rs` 15, `m8_chunks.rs` 9,
  `m7_identity.rs` 3, `m7_props.rs` 2, `m4_props.rs`, `m5_fold.rs`,
  `m5_props.rs`, `m8_props.rs` 1 each. Any assertion edit outside the
  re-quoted rows is listed in the GREEN commit.
- **The net runs at GREEN** (D11 stubs leave every existing row passing
  at RED): GREEN's first full-suite run lists every pre-existing row that
  fails, each classified "oracle follows", "re-quoted (layout)" or FAIL,
  in the GREEN commit.

**GREEN.**
- Regroup the flags; add shape blocks, room, m from all payloads, the
  canonical rules, identity over every shape, and the chain base per
  shape.
- Regenerate the corpus (`mr vectors --out`) and confirm that the
  `--check` and identity rows pass.
- Re-pin every file in §3a's FI-1 column for those values only. Any
  address or chain drift outside the two `GOLDEN` rows is a FAIL.
- The M15 signet cards are recorded as owed (§8).

### FI-2 Chain, mask, sources — item (4)

**Files.**
- mr-codec `bip85.rs`:
  - new `chain`, `ROOT_CHAIN_BASE`, `ROOT_WINDOW`;
  - `PUBLISHED_TEST_TAILS`: the spec's eight published roots plus D10's
    five m10a tails;
  - no cargo feature, and no fixture list in any `src` file.
- New `crates/mr-codec/src/root.rs`: the sources, the raw-input checks,
  T3, T4, T4m, and the root-form reading through
  `seeds::read_ms1(n: usize, s: &str) -> Result<Ms1Plate, Error>`.
- `seeds.rs:1408`: `letter_of(entropy: &[u8]) -> u8` is unchanged;
  `mask_of(entropy: &[u8]) -> u16` is new.
- `lib.rs`.
- New `crates/mr-cli/tests/root_fixtures/mod.rs`, declared once in
  `crates/mr-cli/tests/all.rs` as `mod root_fixtures;`:
  - its doc comment reads "test roots: public; never a real root";
  - `TEST_FIXTURE_TAILS` and the fixture roots;
  - `ptr`, `assert_text`, `POINTER_ROWS`;
  - the §6 journeys.

**Signatures.**
- New: `pub struct ChainLink { pub letter: u8, pub index: u32, pub words: Zeroizing<String>, pub fingerprint: Fingerprint }`.
- New: `pub fn chain(root: &Xpriv, coin: u32, mask: u16) -> Result<Vec<ChainLink>, Error>`.
- New: `pub enum Source { Coins, Dice, Pills }`.
- New: `pub fn root_from_draws(source: Source, input: &str, mask: u16) -> Result<Zeroizing<[u8; 32]>, Error>`.
- New: `pub fn read_root(n: usize, text: &str) -> Result<Zeroizing<[u8; 32]>, Error>`.
- New: `pub fn root_plate_string(entropy: &[u8; 32]) -> Result<String, Error>`, through `ms_codec::encode(Tag::ENTR, &Payload::Entr(..))`.
- Reused: `bip85::derive_entropy(master: &Xpriv, path: &DerivationPath) -> Result<Zeroizing<[u8; 64]>, Error>`.
- Reused: `bip85::bip39_path(words: u32, index: u32) -> Result<DerivationPath, Error>`.

**Fixture roots** are fresh draws by the implementer with Python
`secrets`, never in the spec or the manual, keyed to the §6 journeys:
- FX1 {B, D} (J1, J1x, J1c, J4, J11, J12)
- FX2 {B, C, D, E, F, G, H} (J3)
- FX3 {B, C, D, G, H} and FX4 {E, F} (J3b)
- FX5 {B} and FX6 {D} (the mask-{B} and mask-{D} cases)
- FX7 {B, D} (J2)
- FX8 {B, C, D, G, H, I} (J3c)
- raw `mr root` inputs: FC237 (coins), FD92 (dice), FP22 (pills)

**RED rows** (codec `crates/mr-codec/tests/fi2_root.rs`; scan in
`crates/mr-cli/tests/fi2_scan.rs`):
- `fi_chain_bip85_test_xprv_full_mask_mainnet_signet` (V): §5c L13498
- `fi_chain_abandon_art_full_mask_base_inclusive` (V): L13506–13512
- `fi_chain_two_miss_rules_count_toward_window` (A): L13478–13481
- `fi_chain_t3_window_exhausted` (P): L13493
- `fi_chain_letters_filter_d_at_b_successor_index` (A): L13489
- `fi_mask_bits_word1_word2_layout` (A): L13523–13531
- `fi_mask_reading_bd_vector` (V): L13542
- `fi_mask_reading_b_to_h_vector` (V): L13546
- `fi_mask_reading_b_to_p_vector` (V): L13552
- `fi_root_t4_letter_not_a_refused` (P): L13653
- `fi_root_t4m_empty_mask_refused` (P): L13533
- `fi_root_source_coins_vector` (V): L13623
- `fi_root_source_dice_vector` (V): L13628
- `fi_root_source_pills_vector_and_letters_b_to_h` (V): L13637
- `fi_root_source_all_equal_refused` (P): L13582
- `fi_root_source_empty_input_refused` (P): L13580
- `fi_root_published_tail_refused_any_mask` (P): L13617
- `fi_root_published_list_holds_every_spec_root` (A): L13590–13598
- `fi_root_passphrase_trezor_vector` (V): L14085
- `fi_root_form_ms1_entr_accepted_0x02_and_bad_checksum_refused` (P): L13686–13692
- `fi_root_scan_every_letter_a_phrase_is_listed` (A): L13599. Its coverage is explicit: the spec, TRACE, `crates/*/tests/**` including `tests/vectors/*.json`, and string literals in `crates/*/src/**`. The m10a tails pass through D10.
- `fi_root_scan_flags_an_unlisted_or_misplaced_tail` (A): L13599
- `fi_root_no_fixture_list_or_feature_in_src` (A): L13609

### FI-3 `mr root` and `mr child` — items (5), (5a)

**Files.**
- mr-cli `main.rs` (`enum Command` 99–121: `Root`, `Child`).
- New `crates/mr-cli/src/root.rs` and `child.rs`.
- `common.rs`: new `pub fn ask_until_empty(question: &str) -> Result<Option<Zeroizing<String>>, Failure>` beside `ask` (2109).
- mr-codec `error.rs`: `Procedure`, `pointer_pending`, `DESTROY_LINE_BODY`, the history-off line, the wipe line.
- Secrets print only through `Sink::secret_line`; the fingerprint lines go to stderr.
- `exit_codes.rs` is unchanged.

**Cards for the card-dependent rows.** These rows use cards made by plain
`create --seat-map … --keys …` from `Journey::keys_from_children`, with
`root_mode = false` (§6). FI-3 needs no `create --root`.

**RED rows** (`crates/mr-cli/tests/fi3_root_child.rs`):
- `fi_mr_root_history_off_line_first` (O): L13739, L22968
- `fi_mr_root_prompts_on_stderr` (O): L22980–22988
- `fi_mr_root_coins_236_237_238` (P): L22989
- `fi_mr_root_dice_91_92` (P): L22991
- `fi_mr_root_pills_21_22_23` (P): L22995
- `fi_mr_root_pills_non_list_word_by_position_not_echoed` (P): L22993
- `fi_mr_root_empty_stdin_refused` (P): L13580
- `fi_mr_root_all_equal_inputs_refused` (P): L13582
- `fi_mr_root_pills_toss_rule_first` (O): L22997
- `fi_mr_root_published_input_refused_mainnet_signet` (P): L13617
- `fi_mr_root_draws_over_three_lines_then_empty_line` (A): L22971
- `fi_mr_root_refused_count_asks_no_passphrase` (P): L22974
- `fi_mr_root_passphrase_never_from_a_draws_line` (A): L22979
- `fi_mr_root_words_and_fingerprint_on_stderr_only` (O): L23000–23002
- `fi_mr_root_prints_no_ms1_string` (O): L23003
- `fi_mr_root_t22_root_form_after_nonempty_passphrase_only` (W): L14009
- `fi_mr_root_destroy_line` (O): L23007 [ptr]
- `fi_mr_root_exit_codes` (A): L23019
- `fi_mr_child_prompts_on_stderr_after_root_checks` (O): L23031–23036
- `fi_mr_child_root_over_two_lines_then_empty_line` (A): L23027
- `fi_mr_child_root_or_passphrase_as_argument_refused` (P): L23024, L13968
- `fi_mr_child_root_form_words_and_ms1_accepted` (A): L13686
- `fi_mr_child_refused_root_asks_no_passphrase` (P): L23028
- `fi_mr_child_published_tail_refused_mainnet_signet` (P): L13617
- `fi_mr_child_fingerprint_network_base_index_on_stderr` (O): L23038
- `fi_mr_child_letters_default_every_mask_letter` (A): L23040
- `fi_mr_child_letters_filter_d_at_b_successor_index` (A): L13489
- `fi_mr_child_letter_outside_mask_usage` (P): L23041
- `fi_mr_child_per_seat_lines` (O): L23045–23050
- `fi_mr_child_check_prints_no_words_and_needs_a_card` (P): L23052
- `fi_mr_child_t17_letter_on_no_seat` (O): L23053
- `fi_mr_child_no_seat_matched_exit_1_t23` (P): L23061–23064
- `fi_mr_child_nothing_to_check_without_fingerprints` (P): L23065
- `fi_mr_child_no_card_print_two_cases` (O): L23067 [ptr]
- `fi_mr_child_words_carry_no_passphrase` (O): L23075
- `fi_mr_child_procedure_end_wipe_clause` (O): L13760–13768 [ptr] (the `--check` "now" branch after the pointer included)
- `fi_mr_child_stdout_holds_no_words` (O): L13792
- `fi_mr_child_t22_root_form` (W): L14009
- `fi_root_fixture_accepted_like_any_fresh_root` (A): L13610
- `fi_wipe_line_text` (O): L13746

### FI-4 Shapes in guardrails and verbs — item (2), `verify` per shape (D3a), display id (D9)

**Files.**
- mr-codec `guard.rs`, per shape plus the weaker-shape line: 1006–1077,
  1259, 1425, 1644, 2283.
- mr-cli `create/policy.rs`.
- `create.rs`: `--shapes <file>`, `--room <n>`, `<k>:` overrides.
- `--shape k` on `address.rs:26`, `member.rs:42`, `current.rs:99` and
  `main.rs` `UnitsArgs`.
- `export.rs` 873, 1008, 1117.
- `decode.rs`.
- `upgrade.rs` (`--room`).
- `verify.rs` L600–637 and L865–866 (D3a).
- D9 (a), (b), (c): `address.rs`, `member.rs`, `current.rs`, `units.rs`, `export.rs`, `decode.rs`; (a)'s printers: mr-cli `member.rs:503`, `export.rs:2654`, `:2774`, `create/policy.rs:212`; mr-codec `handout.rs:202` (`DEADLINE_SPEND`) and `:145` (where it is pushed; the shape threaded through its caller), `:1394`; the spend-line tag (mr-cli `export.rs:1218–1222`; codec `export.rs:366`, `:401`) (A11).
- Ripple: §3a's FI-4 row. Only D9's forms and "to this shape" may
  change; any other drift is a FAIL. Core rows run at FI-4 close (§7
  step 9).

**RED rows** (`crates/mr-cli/tests/fi4_shapes.rs`; codec
`crates/mr-codec/tests/fi4_guard.rs`):
- `fi_shapes_file_template_or_preset_blocks` (A): §7 L20612
- `fi_shapes_room_flag_create_and_upgrade` (A): L10035, L10156
- `fi_shapes_room_0_vs_16_members` (A): L10035
- `fi_shapes_t13_hot_seat_in_two_shapes` (P): L20990
- `fi_shapes_t14_lists_display_ids_and_seats` (P): L10042
- `fi_shapes_shape_flag_on_every_k2_line` (O): L10040, L10154 (D9 (a), (b)). On J4d's card (K = 2, §6; RB6-I1): `create`'s report holds exactly 2 runnable `mr current` lines, one with ` --shape 0` and one with ` --shape 1` (the count `fi_shapes_every_printed_mr_command_carries_its_shape` also asserts), and the kit sheets hold none; on J4's card: `mr address --shape 1 <J4> --index 0` prints, on stdout, `member (0, 0): <as today>; shape 1 (id <x₁>)`, `address (receive, index 0, shape 1 (id <x₁>)): <addr>` and every other human-readable line (D9 (b)) beginning `shape 1: `; the same for `current`, `units` and `member --as descriptor` (the default form, `member.rs:50`), whose `member (…)` heading carries the id and whose `receive:`/`change:` lines stay bare (D9 (b); their parse is `fi_shapes_machine_output_stays_parseable_on_k2`'s), `<x₁>` the script's display id (D4 card 4)
- `fi_shapes_display_id_on_a_one_shape_card` (O): L10125 (D9 (c), owner 00:11 ruling). On J1's card (K = 1, D4 card 3): `mr address <J1> --index 0` prints `member (0, 0): chain 0, receive chain; shape 0 (id <x₀>)` and `address (receive, index 0, shape 0 (id <x₀>)): <addr>`, the address the last token and no `shape 0: ` prefix; `current` prints `shape 0 (id <x₀>)` right after its `tip = …` line; `decode` prints the heading; `<x₀>` the script's value
- `fi_shapes_display_id_beside_every_address_member_and_block` (O): L10125 (K = 2: J4 `export`'s member blocks and `decode`'s shape headings, each with its shape's id)
- `fi_shapes_machine_output_stays_parseable_on_k2` (O): L10153–10155, L19153–19155 (RA4-I1). On J4's card: `member --shape 1 --epoch 0 --slot 0 --for-spend --as descriptor` stdout parses as JSON (`serde_json`), its two `desc` values are shape 1's receive and change descriptors, and stderr holds `shape 1 (id <x₁>)`; `member --shape 1 --as md1` prints md1 strings that `md_codec` decodes to shape 1's member; `--as descriptor`'s `receive:`/`change:` lines and `--as policy`'s `policy template:` lines carry no `shape 1: ` prefix
- `fi_shapes_every_printed_mr_command_carries_its_shape` (O): L10040–10041, L10155 (RA4-I2, RB5-I3). On J4d's card (K = 2, §6: an epoch axis and an absolute lock, which `policy.rs:204`'s `has_axis` and the deadline guardrail need; RB6-I1), with D9 (a)'s definition of a runnable command, per source, each count asserted exactly (a missing line fails); the K = 1 guard J1d prints the same lines with no `--shape` and the counts 1, 2, 1, 1:
  - `create`'s report: 2 `mr current` lines (`policy.rs:212`, printed per shape once the guardrails run per shape), one with `--shape 0`, one with `--shape 1`;
  - `member --shape 1 --epoch 0 --slot 0 --for-spend`: 2 `mr member` lines (`handout.rs:1129`, `:1203`), each with `--shape 1`;
  - `export`: one spend line per `spend line of` header; every header names `shape <k> (id <x_k>)` and its line carries `--shape <k>`, at least one header per shape;
  - `address --shape 1 --epoch 0 --slot 0 --min-lead 2000` and the same `member` run (a lead past (0, 0)'s deadline at height 1,260,000, as `m11_member.rs:982–993` refuses OH's): exit 1, 1 `mr current` line each (`deadline_current_line`), with `--shape 1`;
  - the kit sheets: 0 runnable commands (asserted, so a new one is noticed);
  - each `--shape <k>` equals the shape of the member or line it serves (shape 0 lines carry `--shape 0`).
  Re-run, one per verb: the recipe's `mr member … --for-spend` span (it carries the run's own `--epoch 0 --slot 0`; the test drops its `> import.json` redirect, `handout.rs:1127`, before running it) prints shape 1's descriptors (`desc` equal to `member --shape 1`'s); a shape-1 `export` spend line likewise (EPOCH and SLOT filled); the `mr current` line from `address --shape 1`, run, prints shape 1's epoch for slot 0 (equal to `current --shape 1`'s)
- `fi_shapes_export_spend_header_names_the_shape` (O): L10125, L10155 (RA5-M2). On J4's card, `export`'s `spend line of` headers read `[card <d8>, shape <k> (id <x_k>)]` (or `[card <d8>, seating <n>, shape <k> (id <x_k>)]`), and `SPEND_LINE_HOW` reads "of that member's card, shape (and seating)"; on J1's card (K = 1) both are byte-unchanged
- `fi_shapes_deadline_spend_names_the_shape` (O): L10040, L10153 (RA5-M4, RB6-I1). On J4d's card, `address --shape 1 --epoch 0 --slot 0 --min-lead 2000` exits 1 and prints `DEADLINE_SPEND` with "`--for-spend` and `--shape 1`"; on J1d's card the same run prints it byte-unchanged
- `fi_shapes_address_weaker_shape_line` (W): L10039, §6 L18351 — deferred, FOLLOWUPS `mr-address-weaker-shape-warning-undefined` (owner 2026-10-08 05:00 UTC)
- `fi_shapes_guardrails_per_shape` (P): §6 L18349
- `fi_shapes_hot_cold_seed_card_wide` (P): L18352
- `fi_shapes_decode_prints_each_shape_and_letters` (O): L10152
- `fi_shapes_export_every_shape_ranges_per_shape` (A): L10155
- `fi_shapes_capacity_text_per_shape` (P): L10087
- `fi_shapes_create_sorts_keys_branches_and_units` (A): L10111–10113
- `fi_shapes_upgrade_room_with_shapes_non_convention_refused` (P): L10157
- `fi_verify_warns_per_shape_only_shape_1_trips` (W): §6 L18349, D3a
- `fi_verify_warns_per_shape_only_shape_2_trips` (W): §6 L18349, D3a
- `fi_verify_one_shape_card_output_byte_unchanged` (O): D3a (guard)

**Re-quoted:**
- `m11_address_print_check_signer`: TRACE L862 → L16391 "to this shape"; its entry is dropped.
- `m11_fold_address_trailer_every_run` (TRACE L2499, in `m13b_fold_r3.rs`); its allowlist entry (L115) is dropped in the same commit
- `m11_decode_print_implied_map` (TRACE L1292)

**GREEN** also measures 2- and 3-shape card lengths for J1 and J3 against
"about 5 chunks" (L10089), and closes or files FOLLOWUPS
`mr-shape-lengths-measured`.

### FI-5 Seating and per-shape stubs — item (3)

**Files.**
- mr-codec `seating.rs`: 1936, 5243, 5407–5433, 5791; and the shape-0
  reads D3 defers here (RB4-I2): `sorted_groups` at 949, 1091, 2365 (over
  every shape) and the stub reads at 2193, 2282 (`Seater::new`'s
  `card_stubs`), 4283 (any shape's stub).
- `plates.rs`: 858, 881 (`CardStubs::matched_by`, used at 1015 and 1029:
  a plate passes when any stub it carries is any shape's), 920, 987,
  1042–1063 (`check_stubs_on`'s refusal dispatch), 1586, and 2386 (`mint_command`: every stub,
  `KeyCard.policy_id_stubs`, FOLLOWUPS `mr-mk-encode-stub-list`).
- Unchanged from `11b3cdde`: `seating.rs` 3235–3242 and 4560–4630,
  `plates.rs` 1400–1421.

**RED rows** (`crates/mr-codec/tests/fi5_stubs.rs`; CLI
`crates/mr-cli/tests/fi5_stubs.rs`):
- `fi_stubs_per_shape_template_id` (A): §3 L10121
- `fi_stubs_keyed_shape_wallet_policy_id_and_template_id` (A): L10124
- `fi_stubs_plate_minted_with_the_seats_shapes_stubs` (A): L10126
- `fi_card_seating_keyed_seat_only_in_shape_1_pubkeys_tlv` (P): L10106–10110, L10126–10133, O5 (RB3-I2, moved from FI-1 by RB4-I2). A K = 3 card from `encode_card_shapes` whose seat @2 (only shape 1 uses it) has a Pubkeys TLV entry, its mk1 plates minted with shape 1's stub alone (the spec's plate): a plate at @2 with another xpub is refused as a shape-0 keyed seat's would be (same text, seat @2); the matching plate passes the stub check and is seated by step (a0) from the card's xpub, as a shape-0 keyed seat is
- `fi_stubs_check_passes_any_stub_of_any_shape` (P): L10132
- `fi_stubs_shape_0_equals_the_md1` (A): L10133 (guard)
- `fi_stubs_mk_encode_line_carries_every_stub` (O): L10127

### FI-6 `create --root` — item (6)

**Files.**
- mr-cli `create.rs`:
  - `CreateArgs` at 60: `--root -`, `--root-label-set-id`;
  - `seat_map(text: &str, n: usize) -> Result<Vec<u8>, Failure>` at
    652–681 gains `hot`; its texts at 665/676 are re-quoted where pinned;
  - the "has no key" text at 1164, moved before the key checks, with its
    `--root` tail;
  - `role_table` at 890;
  - `zero_replaced` at 2336–2348.
- mr-codec `seating.rs` 5252–5290.
- `create/hotrun.rs`: the stdin order.
- mr-codec `error.rs`: `ROOT_REFUSAL_TAIL_HEAD`, T2, T4–T7, T11m, T16,
  T20c, T20r, T24, and the default-label constant (D7; T24 quotes it, and
  FI-7 reuses it).
- mr-codec `kits.rs` 1636–1662: the "kit <name>, ms1 plate of <L>: engrave
  this ms1 string" print, built here because `create --root` first prints
  it.
- `main.rs`.

**RED rows** (`crates/mr-cli/tests/fi6_create_root.rs`):
- `fi_create_root_value_not_dash_usage_by_position` (P): §7 L20619
- `fi_create_root_passphrase_flag_refused` (P): L13968
- `fi_create_root_prompts_and_stdin_order` (O): L20630–20650 (J3b's two roots)
- `fi_create_root_refused_root_asks_no_passphrase` (P): L20634
- `fi_create_root_t7_passphrase_mismatch_mints_nothing` (P): L13968
- `fi_create_root_t2_no_fingerprints_refused` (P): L10146
- `fi_create_root_capacity_omits_no_fingerprints_lever` (P): L10149
- `fi_create_root_t16_seat_map_required` (P): L13925
- `fi_create_seat_map_hot_token` (P): L13931–13936
- `fi_create_root_t5_root_fills_a_seat` (P): L13843
- `fi_create_root_published_tail_refused_mainnet_signet` (P): L13617
- `fi_create_root_ms1_string_accepted` (A): L13686
- `fi_create_root_t6_both_forms_end_with_tail` (P): L13944 [ptr] (J2 Dan B; FX5 `dan=cosigner:B`; FX5 `--seat-map C,B`)
- `fi_create_root_t11m_general_and_no_seat_forms` (P): L20714–20718 [ptr] (J1 `--seat-map B,E`; FX5 `--seat-map C,…`; J3c letter I)
- `fi_create_root_disjoint_masks_refused` (P): L20719 [ptr] (J3b, a letter in both masks)
- `fi_create_root_seeds_letter_in_mask_refused_unless_child` (P): L20722 [ptr] (J3c old C)
- `fi_create_root_t20c_cases` (P): L20663 [ptr] (J1x signer passphrase; other words; `00000000` right and wrong; J3c Carol's G)
- `fi_create_root_t20c_only_beside_a_matching_seat` (P): L20671 [ptr]
- `fi_create_root_t20c_fact_line_byte_identical_three_causes` (P): L20672–20680 [ptr] (J3)
- `fi_create_root_t20c_j2_no_fact_line` (P): L20663 [ptr]
- `fi_create_root_t20r_three_causes` (P): L20690 [ptr] (J1x causes a, b, c)
- `fi_create_root_t20r_mask_b_each_cause` (P): L20690 [ptr] (FX5)
- `fi_create_root_t20r_fact_line_mask_bd_map_db` (P): L20695 [ptr]
- `fi_create_root_t20r_heir_key_at_mask_d` (P): L20690 [ptr] (FX6)
- `fi_create_root_no_keys_prints_every_path` (O): L20985
- `fi_create_root_has_no_key_tail` (O): L20706
- `fi_create_root_zero_replaced_names_root_child` (O): L20680
- `fi_create_root_fingerprint_line_on_stderr` (O): L20703
- `fi_create_root_plate_string_after_every_check` (O): L13666
- `fi_create_root_heir_plate_string_on_stderr` (O): L13676 (J1 "kit bob, ms1 plate of D")
- `fi_create_root_stdout_holds_no_secret_or_root_fingerprint` (O): L13792
- `fi_create_root_report_first_line` (O): L20627
- `fi_create_root_letter_a_lines` (O): L13836, L13839 (J2 Dan A, J4)
- `fi_create_root_on_no_signer_line` (O): L13655
- `fi_create_root_report_per_shape_and_one_root_lines` (O): L20738–20748 (J2 heir-path line, J3)
- `fi_create_root_passphrase_line_every_root_run` (O): L13976
- `fi_create_root_t22_root_form` (W): L14009
- `fi_create_root_label_set_id_usage_without_root` (P): L13878
- `fi_create_root_t24_on_stderr_quotes_default_label` (W): L13891
- `fi_create_root_order_of_the_run` (A): L20979–20993
- `fi_create_root_rerun_prints_the_same_strings` (A): L20953

**Re-quoted:** `m13a_create_never_generates_seed` (TRACE L1169 → §7 L21680).

### FI-7 Kits — items (7), (7a), (7b)

**Files.** mr-codec `kits.rs`:
- 590, 1193;
- 1520 `build_kits(card: &KitCard, roles: &[RoleDecl]) -> Result<Kits, Error>`;
- 1636–1662: the other mint lines end "end with Ctrl-D";
- 2338–2340;
- 2518, 2998;
- 3126 `remint_note(card: &KitCard, sheet: &[String], hot_path_needed: bool) -> String`;
- 3039.

The labels use FI-6's constants. The no-`mr` sheet is printed in FI-10
(it needs section 9 in the spec).

**RED rows** (`crates/mr-cli/tests/fi7_kits.rs`):
- `fi_kits_creator_root_plate_note_no_restore_note` (O): §5c L13701–13716 [ptr]
- `fi_kits_creator_with_a_non_root_seed_carries_both_notes` (O): L13697 (J1c)
- `fi_kits_heir_keeps_the_restore_note` (O): L13735 (guard)
- `fi_kits_root_plate_note_two_moved_sentences` (O): L13710–13714 [ptr]. Whole note, with "Never give it to `create` after this first card's sitting" in the printed case; identical with and without a passphrase and with and without `--root-label-set-id`.
- `fi_kits_root_made_plate_line_and_mint_lines_end_with_ctrl_d` (O): L13676–13685
- `fi_kits_root_plate_default_label_byte_exact` (O): L13856
- `fi_kits_root_plate_plain_label_with_set_id` (O): L13880
- `fi_kits_offline_guessing_note` (O): L20789 [ptr]
- `fi_kits_layout_note` (O): L13972 [ptr]
- `fi_kits_passphrase_line` (O): L13976
- `fi_kits_index_line` (O): L20797
- `fi_kits_root_rehearsal_line` (O): L20804 [ptr]
- `fi_kits_creator_notes_t8_destroy_history_off_wipe_lines` (O): L20800–20817 [ptr]. The J1 creator's notes carry the T8 line, `DESTROY_LINE_BODY`, the history-off line and the wipe line, each from its one constant.
- `fi_kits_j11_line_own_letters_only` (O): L20859 [ptr]
- `fi_kits_later_card_line` (O): L20818 [ptr]
- `fi_kits_key_source_gloss` (O): L20767 [ptr]
- `fi_kits_second_card_copy_line` (O): L20781
- `fi_kits_extras_place_storage_and_labels` (O): L20774–20780
- `fi_kits_heir_plate_line_no_passphrase` (O): L20823
- `fi_kits_named_lines_identical_with_and_without_passphrase` (O): L14060–14068
- `fi_kits_no_passphrase_in_any_kit_output` (O): L13990
- `fi_kits_remint_sheet_shapes_file_room_and_seat_map_hot` (O): L22030–22036 (J4)
- `fi_kits_remint_first_line_root_and_non_root` (O): L22037 (J12)
- `fi_kits_remint_child_source_and_other_kits_mk1` (O): L22044–22050 [ptr]
- `fi_kits_remint_mismatch_line` (O): L22060 [ptr]
- `fi_kits_j4_remint_without_root_same_digest` (A): L22057
- `fi_kits_j3_remint_from_sheet_same_digest` (A): L22057

**Re-quoted:** `jf4_nit_j1h_kits_print_an_ms_encode_line_for_the_ms1_plates` (TRACE L4062, quote amended).

### FI-8 Closing checklist — items (9), (9a), (9b), (9c)

**Files.**
- mr-codec `kits.rs:3862` `bundle_checklist(entries: &[BundleEntry]) -> Vec<String>`.
- `guard.rs:2956` `unengraved_lines(u: &Unengraved) -> Vec<String>`. `Unengraved` (2879) gains the `--root` inputs, its 5 literals in 5 files updated in RED (A8; the sixth hit, `m9_guard.rs:781`, is a return type).
- mr-cli `create.rs` 3330–3450.
- The destroy line and the T8 line come from D7's constants.
- T20's sentence goes in `unengraved_lines`.
- Ripple: §3a's FI-8 column (12 snapshots and 2 sources holding
  `SIGNER_CHECK`, `create.rs:3463`). Only that line becomes the per-shape
  form; any other drift in a non-root run is a FAIL.

**RED rows** (`crates/mr-cli/tests/fi8_checklist.rs`; codec
`crates/mr-codec/tests/fi8_unengraved.rs`):
- `fi_checklist_t20_root_opening_and_set_id` (O): §6 L19347, §7 L20875 [ptr]
- `fi_checklist_t20_seeds_placeholder_names_other_seeds` (O): L20878 [ptr] (J1c)
- `fi_checklist_t20_never_leave_a_seed_out` (O): L20889 [ptr]
- `fi_checklist_non_root_lines_unchanged` (O): L19356 (guard; scoped to §6 "Unengraved sets"' lines, item (9a), not the whole checklist)
- `fi_checklist_words_prefix_before_typing_lines` (O): L13783
- `fi_checklist_signer_screen_line_per_shape` (O): L20928 (J3, and the K = 1 form "shape 0 (id …)")
- `fi_checklist_root_order_destroy_line_last` (O): L22343–22347 [ptr]
- `fi_checklist_heir_plate_check_and_rerun_branch` (O): L20933–20942 [ptr]
- `fi_checklist_t8_line` (O): L20944 [ptr]
- `fi_checklist_t20_one_word_wrong_and_right` (P): L20875
- `fi_checklist_t20_zero_record_written_and_left` (P): L20884
- `fi_checklist_t20_heir_word_set_omitted_exit_1` (P): L20921
- `fi_checklist_t20_j8_heir_passphrase_seed_reexported_without_it` (P): L20863–20868 [ptr] (RF9-I4: exit 1, "never wipe a signer that holds someone else's seed", no other "wipe")
- `fi_checklist_t8_root_plate_as_ms1_and_words` (P): L20944
- `fi_checklist_j1_heir_plate_check_passes` (P): L20933
- `fi_checklist_remake_after_t20_failure_same_strings` (A): L20953–20965 (J1c)
- `fi_checklist_non_root_has_no_t23` (O): L20895 (guard)

**Re-quoted** (expectation only): `jf6_s50_1_checklist_step_heir_line_signer_last` (TRACE L4303).

**Unchanged:** `m9_guard_unengraved_text` (L1051) and `m9_guard_unrecoverable_line_keys` (L725).

### FI-9 Printed ms-cli commands — items (10), (10a)

**Files.**
- mr-codec `kits.rs:45` `MS1_RESTORE_NOTE`.
- `handout.rs:1195`.
- The 12 snapshots that hold the note (10 `m13a_fold_r5__*`, `pe__create_height8_out.txt`, `gs__create_height31_out.txt`), the 2 `cli_tests__m11_golden__member_*` snapshots that hold the recipe (A5), and `pr38_kit_notes.rs`.

**RED rows** (`crates/mr-cli/tests/fi9_ms_cli.rs`, plus the renamed rows in
place):
- `jf6_s50_12_ms1_restore_note_reads_the_plate_on_stdin` (O): §7 L22142. Split from `jf6_s50_12_ms1_restore_note_quotes_the_plate` (TRACE L4325), which is retired.
- `jf6_s50_12_recipe_step_four_reads_the_plate_on_stdin` (O): L22183
- `fi_recipe_step_four_root_plate_clause` (O): L22183
- `fi_no_printed_ms_decode_quoted_or_language_without_dash` (O): L22142

**Re-quoted:**
- `pr43_ms1_restore_note_language_placeholder`: TRACE L8139 → L22158; its entry is dropped.
- `jf4_16_recipe_step_four_says_how_an_ms1_seed_reaches_a_signer` (TRACE L4047).

### FI-10 Procedure pointer, procedures, and the texts the gate holds — items (12), (12a), (11), (8)

**Commits:**

1. **(12a), one commit.**
   - Change spec L18137–18138 (step 1's parenthesis, as item (12a)
     words it) and L18215 ("a conventional (0 … 15) BIP-85 child's key at
     a cold seat").
   - Run `fh_1_help_prints_the_procedure_word_for_word`; it fails, and
     that failure is the RED evidence, quoted in the message.
   - Change `SEAT_KEY_PROCEDURE` (`error.rs:26`, `:104`) to match, and run
     it again; it passes.
   - The commit holds the spec and the code change only.
2. **Spec: the thirteen sections**, cleaned per D6. Then
   `python3 scripts/trace-quote-check.py` must report 0 new and 0 stale.
   The procedures doc is kept in step.
3. **RED:**
   - the rows below;
   - `fh_1` amended (below);
   - `ptr` flipped to the literal pointer, so every [ptr] row fails;
   - stubs for `procedure_pointer` (`todo!()`) and `ROOT_PROCEDURES`
     (13 empty pairs).

   The RED count is FI-10's 18 rows, plus `fh_1`, plus the 33 [ptr]
   rows of FI-3 … FI-8 = **52** (FI-10's own 5 [ptr] rows are among its
   18).
4. **GREEN:**
   - `procedure_pointer`, `ROOT_PROCEDURES`, and `mr --help` (`main.rs:46`);
   - every `pointer_pending` call replaced, and `pointer_pending` deleted;
   - the no-`mr` sheet (heading and body) after the root-plate note;
   - item (11) in `seed_plate_disagree_text` (`error.rs:4053`, for
     `kind == "record"` only, ending in `SEAT_KEY_POINTER`);
   - item (8)'s seed rehearsal line beside
     `closed_own_seat_note(network: Network, executor: Option<&str>) -> String`
     (`kits.rs:2190`; 2272–2300, 3039, 2296–2330, 2484–2488, 2492);
   - T22's seed form in `create` and `upgrade`;
   - the snapshots these non-root texts reach, re-pinned.

**RED rows** (`crates/mr-cli/tests/fi10_pointer.rs`):
- `fi_help_prints_the_thirteen_procedures_word_for_word` (O): §5c (the new block)
- `fi_help_prints_each_section_name_as_a_heading` (O): L14115
- `fi_every_printed_pointer_names_a_section` (A): L14116
- `fi_no_text_holds_the_pointer_placeholder` (A): D2
- `fi_pointer_rows_all_assert_the_full_pointer` (A): D2
- `fi_root_refusal_tail_byte_for_byte_and_no_remedy_words` (O): L13950 [ptr]
- `fi_shortened_texts_hold_no_branch_words` (O): L14157
- `fi_safety_one_liners` (O): L13951–13958
- `fi_t23_kept_verbatim_and_after_the_mr_child_clause` (O): L14077
- `fi_same_fp_record_sentence_ends_with_seat_key_pointer` (P): §7 L20913
- `fi_t20_wrong_signer_written_fingerprint_takes_same_fp` (P): L20905–20915 (J1x)
- `fi_seed_rehearsal_line_by_kit_mode` (O): L20833–20857 [ptr] (J8 sealed)
- `fi_seed_rehearsal_line_absent_with_only_a_root_plate` (O): L20833
- `fi_seed_rehearsal_line_identical_with_and_without_passphrase` (O): L20836 [ptr]
- `fi_t22_seed_form_in_create_and_upgrade` (W): L14016 [ptr]
- `fi_no_mr_sheet_word_for_word_in_the_creator_kit_only` (O): L13716–13734
- `fi_no_mr_sheet_holds_no_ids_or_card_values` (O): L13722
- `fi_root_plate_note_pointers` (O): L13707–13710 [ptr]

**Re-quoted** (expectation): `fh_1_help_prints_the_procedure_word_for_word`. Fold H's block must be followed immediately by the first section's heading, and the thirteenth section must end the help.

**Unchanged:** `jf3_mc_record_other_path_blames_the_record` (TRACE L3844).

### FI-11 Docs, item (13), final review

1. TRACE: confirm the per-phase sections (each phase wrote its own rows)
   and add the section header "Fold I: one `mr1` card per seed set
   (build)". Expect `trace-quote-check` to report 189 allowlisted (193 − 4:
   FI-1, FI-4 ×2, FI-9), 0 new, 0 stale.
2. Errata: an entry "Fold I: one mr1 card per seed set" beside E58's
   "Fold H", covering D1–D11 and the D3a and O5 rulings.
3. FOLLOWUPS:
   - close each `mr-fold-i-root-mode` line by its GREEN commit;
   - write the new `mr-verify-per-shape-erratum` (status `owed-to-spec`):
     item (13)'s three files — `verify` warns per shape (D3a);
     `create/sibling.rs` and `history.rs` check every card seat (O5);
   - update `mr-mk-encode-stub-list`, `mr-ms1-restore-note-ms-decode-stdin`,
     `mr-shape-lengths-measured` and `mr-root-procedures-doc` (with D6's
     ruling);
   - add the M15 line (§8).
4. **Item (13):**
   `git diff --stat origin/master -- crates/mr-codec/src/hot.rs crates/mr-cli/src/exit_codes.rs`
   prints nothing; the output is quoted in the commit. `verify.rs` (D3a),
   `history.rs` and `create/sibling.rs` (O5) are the ruled deviations.
5. PR body notes: the PR body names the `m4_*` header rows the flag
   regrouping breaks (FI-1 "Re-quoted (layout)", 11 rows) and their new
   expectations, and the three ruled item (13) deviations (D3a, O5).
6. Final cross-phase whole-diff review, two independent lenses:
   - (A) wire and identity soundness;
   - (B) spec, text and test integrity.

   Each report (`design/agent-reports/whole-diff-mr-fold-I-final-{A,B}.md`)
   is persisted in its own commit before any fold, and the loop runs until
   0 Critical / 0 Important.

### FI-12 Toolkit manual — lockstep, own branch

In `bg002h/mnemonic-toolkit`, branch `claude/fold-i-manual`, `45-mr.md`:
- `mr root`, `mr child`;
- `create`'s `--shapes`, `--room`, `--root -`, `--root-label-set-id`;
- `--seat-map`'s `hot`;
- `--shape` on `member`, `address`, `current`, `units`;
- every root-mode text, both labels and T24;
- the procedures in their cleaned spec form (D6);
- the `create` section opening with the recommended-route sentence
  (L13447–13452);
- examples taken only from the spec's root vectors (FOLLOWUPS
  `mr-published-roots-manual-lint`);
- the shell checks (FOLLOWUPS `mr-wipe-line-shells`, fish first).

It merges after this repo's PR.

## 4. Coverage: item → phase → rows

| Item | Phase | Rows |
|---|---|---|
| (1) layout, identity, room default, vectors | FI-1 | `fi_card_*` + 7 re-quoted |
| (2) shapes in guardrails and verbs | FI-4 | `fi_shapes_*` + 3 re-quoted |
| `verify` per shape (ruled deviation, D3a) | FI-4 | `fi_verify_*` (3) |
| `sibling.rs`, `history.rs` every card seat (ruled deviation, O5) | FI-1 | `fi_card_verify_checks_seats_…`, `fi_card_sibling_card_*`, `fi_card_hot_history_*`, `fi_card_sibling_and_history_one_shape_output_unchanged` |
| (3) seating, stubs, the `mk encode` line | FI-5 | `fi_stubs_*` |
| (4) chain, mask, sources, fixtures, scan | FI-2 | `fi_chain_*`, `fi_mask_*`, `fi_root_*` (FI-2) |
| (5) `mr root`, `mr child` | FI-3 | `fi_mr_root_*`, `fi_mr_child_*`, `fi_root_fixture_*`, `fi_wipe_line_text` |
| (5a) the destroy line and its kept list | FI-3 (constant), FI-7, FI-8 | `fi_mr_root_destroy_line`, `fi_kits_creator_notes_t8_destroy_…`, `fi_checklist_root_order_destroy_line_last` |
| (6) `create --root` | FI-6 | `fi_create_root_*`, `fi_create_seat_map_hot_token` + 1 re-quoted |
| (7) kits | FI-7 | `fi_kits_*` + 1 re-quoted |
| (7a) the two labels, T24 | FI-6 (constants, T24), FI-7 | `fi_kits_root_plate_default_label_byte_exact`, `…_plain_label_with_set_id`, `fi_create_root_t24_…` |
| (7b) the moved sentences | FI-7 | `fi_kits_root_plate_note_two_moved_sentences` |
| (8) the seed rehearsal line, T22's seed form | FI-10 | `fi_seed_rehearsal_line_*`, `fi_t22_seed_form_in_create_and_upgrade` |
| (9) the closing checklist | FI-8 | `fi_checklist_*` + 1 re-quoted |
| (9a) | FI-8 | `fi_checklist_t20_root_opening_and_set_id`, `fi_checklist_non_root_lines_unchanged` |
| (9b) | FI-8 | `fi_checklist_t20_seeds_placeholder_names_other_seeds` |
| (9c) | FI-8 | `fi_checklist_t20_never_leave_a_seed_out` |
| (10) | FI-9 | `jf6_s50_12_ms1_restore_note_reads_the_plate_on_stdin`, `fi_no_printed_ms_decode_…`, `pr43_…` |
| (10a) | FI-9 | `jf6_s50_12_recipe_step_four_…`, `fi_recipe_step_four_root_plate_clause`, `jf4_16_…` |
| (11) | FI-10 | `fi_same_fp_…`, `fi_t20_wrong_signer_…` |
| (12) | FI-10 | the other FI-10 rows |
| (12a) | FI-10 commit 1 | `fh_1_…` (amended again in step 3) |
| (13) | FI-11 | the `git diff --stat` check (`hot.rs`, `exit_codes.rs`) |
| (14) | every phase | §5 |
| FOLLOWUPS `mr-mk-encode-stub-list` | FI-5 | `fi_stubs_mk_encode_line_carries_every_stub` |
| FOLLOWUPS `mr-shape-lengths-measured` | FI-4 | measurement |
| FOLLOWUPS `mr-upgrade-room-text` | FI-4 | exit code only |
| FOLLOWUPS `mr-root-procedures-doc` | FI-10, FI-12 | FI-10 rows |
| FOLLOWUPS `mr-ms1-restore-note-ms-decode-stdin` | FI-9 | FI-9 rows |
| FOLLOWUPS `mr-root-non-english` | FI-2 | `fi_root_form_ms1_entr_accepted_0x02_and_bad_checksum_refused` |
| FOLLOWUPS `mr-published-roots-manual-lint`, `mr-wipe-line-shells` | FI-12 | manual |

Counts per phase are A6's output (§12).

## 5. B6 §6 groups → phase and rows

| B6 group | Phase(s) | Rows (names in §3) |
|---|---|---|
| New: `chain()`, mask vectors, mask reading, T4m | FI-2 | `fi_chain_*`, `fi_mask_*`, `fi_root_t4m_…` |
| New: disjoint masks, `--seeds` in a mask, T11m, T6, T20c | FI-6 | `fi_create_root_disjoint_…`, `…_seeds_letter_in_mask_…`, `…_t11m_…`, `…_t6_…`, `…_t20c_cases` |
| New: `mr child` (filter, `--check`, no-card, exits, T17) | FI-2, FI-3 | `fi_chain_letters_filter_…`, `fi_mr_child_*` |
| New: `mr root` sources, counts, refusals, toss rule | FI-2, FI-3 | `fi_root_source_*`, `fi_mr_root_*` |
| New: published tail × verb × network | FI-3, FI-6 | `fi_mr_root_published_…`, `fi_mr_child_published_…`, `fi_create_root_published_…` |
| New: scan; fixture accepted | FI-2, FI-3 | `fi_root_scan_*`, `fi_root_fixture_accepted_…` |
| New: destroy line; fingerprint lines; T20r causes; mask {B}; T20c beside a match; no `--keys` | FI-3, FI-6, FI-7, FI-8 | `fi_mr_root_destroy_line`, `fi_kits_creator_notes_t8_destroy_…`, `fi_checklist_root_order_destroy_line_last`, `fi_create_root_t20r_*`, `…_t20c_only_beside_…`, `…_no_keys_…` |
| New: root form, arguments refused, history-off, wipe, first line, no-card print, "on the offline computer" | FI-3, FI-6, FI-7 | `fi_mr_child_root_form_…`, `…_as_argument_refused`, `fi_mr_root_history_off_…`, `fi_wipe_line_text`, `fi_create_root_report_first_line`, `fi_mr_child_no_card_print_…`, the [ptr] kit lines |
| New: T20 `00000000`; `zero_replaced`; J3 screen lines; J1 bag sheet; J12 sheet; re-quotes; rules 1–11; T2–T8, T13, T14, T16, T17; J1 T20; heir check; J3b T8; J4 re-mint; J2 extras; letter A; room; J3 re-mint | FI-1, FI-4, FI-6, FI-7, FI-8 | `fi_card_canon_*`, `fi_checklist_t20_*`, `…_zero_replaced_…`, `…_signer_screen_line_per_shape`, `fi_kits_*`, `fi_shapes_room_*`, `fi_create_root_letter_a_lines` |
| F8's rows | FI-3, FI-6, FI-7, FI-8, FI-10 | `fi_t20_wrong_signer_…`, `fi_kits_creator_root_plate_note_…`, `fi_mr_root_draws_over_…`, `fi_create_seat_map_hot_token`, `fi_checklist_words_prefix_…`, `fi_kits_j11_line_…` |
| F9's rows | FI-3, FI-6, FI-7, FI-10 | `fi_create_root_plate_string_…`, `fi_kits_index_line`, `fi_same_fp_…`, `fi_mr_child_procedure_end_wipe_clause`, `fi_mr_root_prompts_on_stderr`, `fi_create_root_t20r_heir_key_at_mask_d` |
| F10's rows (RF9-I4 included) | FI-3, FI-6, FI-7, FI-8, FI-9, FI-10 | `fi_root_plate_note_pointers`, `jf6_s50_12_…`, `fi_create_root_heir_plate_string_…`, `…_stdout_holds_no_…`, `fi_checklist_t8_line`, `fi_checklist_t20_j8_heir_passphrase_seed_reexported_without_it`, `fi_kits_no_passphrase_…`, the T22/T23 rows, `fi_root_passphrase_trezor_vector` |
| F11's rows | FI-3, FI-6, FI-7, FI-9, FI-10 | `fi_kits_named_lines_identical_…`, `fi_kits_layout_note`, the T22 rows, `fi_no_printed_ms_decode_…`, `fi_mr_root_destroy_line` |
| F12's rows | FI-6, FI-7, FI-10 | `fi_kits_root_plate_plain_label_…`, `fi_create_root_label_set_id_usage_…`, `fi_kits_offline_guessing_note`, `fi_seed_rehearsal_line_*`, `fi_create_root_t11m_…`, `fi_create_root_t20c_j2_no_fact_line` |
| F13's rows | FI-6, FI-7, FI-10 | `fi_create_root_t20c_fact_line_byte_identical_three_causes`, `fi_create_root_t6_both_forms_…`, `fi_seed_rehearsal_line_by_kit_mode`, `fi_kits_second_card_copy_line` |
| B1's rows | FI-10 | `fi_every_printed_pointer_…`, `fi_root_refusal_tail_…`, `fi_shortened_texts_…`, `fi_safety_one_liners`, `fi_t23_kept_…`, `fi_same_fp_…` |
| B2's rows | FI-10 | `fi_no_mr_sheet_*`, `fi_root_plate_note_pointers` |
| B3's rows | FI-8, FI-10 | `fi_checklist_root_order_destroy_line_last`, `fi_no_mr_sheet_word_for_word_…`, `fi_checklist_t20_root_opening_and_set_id` |
| B4's rows | FI-3, FI-8 | `fi_mr_root_destroy_line`, `fi_checklist_root_order_destroy_line_last`, `fi_checklist_t20_root_opening_and_set_id` |
| B5's rows | FI-3, FI-6, FI-7, FI-8 | `fi_checklist_t20_seeds_placeholder_…`, `fi_mr_root_destroy_line`, `fi_kits_root_plate_default_label_byte_exact`, `fi_create_root_t24_…` |
| B6's rows | FI-7, FI-8, FI-9 | `fi_checklist_t20_never_leave_a_seed_out`, `fi_checklist_remake_after_t20_failure_same_strings`, `fi_kits_root_plate_note_two_moved_sentences`, `fi_recipe_step_four_root_plate_clause` |

## 6. Journeys as test helpers (`crates/mr-cli/tests/root_fixtures/mod.rs`)

From `design/agent-reports/fold-I-B6-journeys.md` (B6 §5). The cast:
Alice is the creator, Bob and Carol are heirs, Dan and Eve are co-signers.
O1 is closed.

**API:**
- `pub struct Journey { pub template: String, pub shapes_file: Option<String>, pub roots: Vec<&'static FixtureRoot>, pub roles: Vec<String>, pub seat_map: String, pub keys: Vec<String>, pub extra_args: Vec<String> }`
- `impl Journey { pub fn create_args(&self, network: &str, root_mode: bool) -> Vec<String>; pub fn stdin(&self, passphrases: &[&str]) -> String; pub fn keys_from_children(&mut self, network: Network, passphrase: &str) }`

The keys are derived from the fixture root's children at each seat's
convention path through mr-codec, as the sitting's signers export them.
With `root_mode = false`, `create_args` omits `--root -` (FI-3's cards).
There is one constructor per journey.

| Helper | Card | Journeys file |
|---|---|---|
| `j1` | `wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))`, FX1 {B, D}, `--keys @0=REC_B @1=REC_D --role alice=creator:B,D --role bob=heir:D --seat-map B,D` | L13–31 |
| `j1x(case)` | J1 failure cases: `SignerPassphraseAtCreate` (T20c), `SignerPassphraseAfterCreate` (T20 exit 1), `TwoPassphrases` (T20r a), `ChildOnSignet` (T20r b), `MaskBOnly(cause)` (FX5, T20r a/b/c), `HandWrittenFingerprint` (`same_fp`) | L32–46 |
| `j1c` | B5's SB4-I1 variant: J1 plus seat @2 letter C, a seed of Alice's that no root made, `alice=creator:B,C,D`, root FX1 {B, D} (C in no mask), seed C with no passphrase of its own given by `--keys @2=` only | trace-rows L371–380 |
| `j2(dan)` | seats @0 B Alice, @1 Dan (co-signer, letter `dan` ∈ {A, B, C}), @2 Eve (co-signer), @3 D Bob (heir); FX7 {B, D}; `--keys @0= @1= @2= @3=`, `--role alice=creator:B,D --role bob=heir:D --role dan=cosigner:<L> --role eve=cosigner:<M>`, `--seat-map B,<Dan>,<Eve>,D` | L47–56 |
| `j3` | shape 0 `wsh(or_d(multi(2,@0,@1,@2),and_v(v:pkh(@3),older(52560))))`, shape 1 `multi(3,@0,@1,@2,@4,@5)` … `pkh(@6)`, shape 2 `multi(2,@4,@5)` … `pkh(@3)`; FX2; `--role alice=creator:B,C,D,E,F,G,H --role bob=heir:D --role carol=heir:G --seat-map B,C,E,D,F,H,G` | L57–67 |
| `j3b` | J3's card, `--root - --root -`, FX3 {B, C, D, G, H} and FX4 {E, F} | L68–72 |
| `j3c(case)` | J3 with FX8, cases `OldCInSeeds` (the `--seeds` letter-in-mask refusal), `LetterINoSeat` (T11m), `CarolOwnG` (Carol's own G by `--keys @6=`: T20c) | L72–81 |
| `j4` | J1's template plus `@2` in a second shape (`--shapes FILE`), `--hot-child B:24 --hot @2 --first-hot-child B --seat-map B,D,hot` | L82–86 |
| `j4d` (RB6-I1) | J4 with an epoch axis and an absolute lock: both shapes' templates take OH's heir branch `and_v(v:pkh(@1),after(1260000))` in place of `older(52560)` (shape 0 `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))`, shape 1 the same with `@2` added as J4 adds it), each shapes-file block with `delta-blocks 52560`; `create` args: `--shapes FILE --network <net> --height <h> --time <t>` (the tip `m13a_common::Cr` passes, `m13a_common/mod.rs:211–215`), `--hot-child B:24 --hot @2 --first-hot-child B --seat-map B,D,hot`, J1's roles and `--keys`; no `--root` (FI-4 precedes FI-6) | RB6-I1 |
| `j1d` (RB6-I1) | the K = 1 guard: J1 with OH's template `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))` and `--delta-blocks 52560`, the same tip, roles and `--keys` (as `jf3_items.rs:2728` does for OH) | RB6-I1 |
| `j8` | J3's card with Carol's own seed, letter K (in no mask), `--keys @6=`, `--seat-map … K`, `carol=heir:K`, sealed kit | L98–105 |
| `j11` | J1's creator kit: the J11 line, `mr child --letters B` | L106–107 |
| `j12` | J1's re-mint from the printed sheet, with no card | L108–112 |

## 7. Process gates (per phase close; CLAUDE.md "Process gates")

1. `cargo nextest run --locked > fiN.log 2>&1`, run once; grep the log.
2. `cargo test --locked --doc`
3. `cargo fmt --check`
4. `cargo clippy --locked --all-targets -- -D warnings`
5. `bash ci/repro/vendor-freshness.sh` (no dependency change is planned)
6. `python3 scripts/trace-quote-check.py`: 0 new and 0 stale at **every**
   phase.
7. The phase's TRACE rows by exact name:
   `cargo nextest run --locked -E 'test(/(^|::)(row_1|…)$/)'`. The matched
   count is quoted against `grep -c '| FI-n |' design/TRACE_mr_v0_1.md` in
   the phase-close commit. A short or empty count is a FAIL. FI-10's run
   includes every [ptr] row.
8. From FI-1 on: `python3 scripts/fold-i-identity.py --check`.
9. **Owner-run** (not runnable here): the M14 `#[ignore]`d Core rows,
   `scripts/regtest-spend/run.sh <core-bin-dir>`, on Brian's machine or in
   CI's `regtest` job. They run at FI-1 close (FI-1 moves epoch-1
   addresses of `create` cards), at FI-4 close (D9 changes the `member`
   and `address` lines `m14_regtest.rs` and `address_of` read) and at FI-11. No phase but FI-1 moves an
   address; an address drift in any other phase is a FAIL.
10. (Dropped by the owner's 01:41 UTC ruling: no per-phase review; the
    final whole-diff review in FI-11 covers every phase.) Clippy and fmt
    run under the pinned toolchain (`rust-toolchain.toml`, 1.85.0): on
    this machine `/usr/bin/cargo` bypasses rustup, so call the
    toolchain's own `cargo` (`$(rustup which cargo)` dir on PATH).
11. Never `--release`; keep `target/` off `/tmp`.

## 8. Owner actions this build creates (not done by the build)

- Re-make the M15 signet test cards with the new build and retire the old
  build:
  - owner-heir (`m15-dfa943`)
  - 2of3-heir (`m15-cb3a77`)
  - Q13 pruned (`m15-c44813`)
  - Q13 two seats (`m15-d9b678`, whose member (2, 0) also moves with the
    room)
  - Q13 added wait (`m15-b2ee03`)

  This includes their mk1 plates and Coldcard registrations.
- Run the Core rows at FI-1, FI-4 and FI-11 (§7 step 9).

## 9. Risks and open items

- **Ruled** (no open item remains):
  - O1 (journeys, `fold-I-B6-journeys.md`).
  - O2 (owner 23:31 UTC, "Clean them", D6).
  - O3 (coordinator, D1).
  - O4 (owner 23:34 UTC, "Warn per shape", D3a). The erratum is owed:
    FOLLOWUPS `mr-verify-per-shape-erratum`.
  - O5 (owner 2026-10-07 23:56 UTC, decision card "Check every seat",
    D3): `sibling.rs` and `history.rs` read `CardSeats`; the erratum
    covers them too.

## 10. Deferred Minors and Nits (→ FOLLOWUPS `mr-fold-i-deferred-minors`)

- RA-M2: the no-`mr` sheet's heading. Partly met by D6's "heading line plus body".
- RA-M3: rows for `--shapes`' exclusivity with the template and the `<k>:` overrides.
- RA-M4: list the snapshot ripple of FI-10's non-root texts.
- RA-M5: name `jf14_create_keys_refusal_names_paths`, `jf4_2a_remint_note_keys_are_plates_or_records` and `jf7_rr_a_n4_…` as regressions; `create.rs:1093` in FI-6's files.
- RA-M7: the smaller B6 checks (RF7-I1 "matches", the SB4-I1 probe, RF10-I2 exclusions, the hot child's ms1 print, the offline-computer prefixes, "if this root was made", dice "another character", `hot` in any case).
- RA-M8: `procedure_pointer` "by nothing else", a set-equality row.
- RB-M1: the guard rows' RED counts. Marked (guard) here; the count is in A6.
- RB-M4: the scan rows' synthetic inputs, and the ×N expansion of the spec's compressed roots.
- RB-N2: §1 says `hmac` and `sha2` are vendored; mr-codec's HMAC comes via `bitcoin::hashes`.
- RA2-M2: `verify`'s "(0, 0) policy id" line under D9 and D3a (per shape or not; the guard's scope).
- RA2-M3: D6's cleaning rule for sub-section references (`§5.2`), step references (`§3 step 8`) and the 5.1–5.4 headings' T-numbers.
- RA2-M5: D10 widens `PUBLISHED_TEST_TAILS` beyond the spec's definition; erratum or `TEST_FIXTURE_TAILS` instead.
- RB2-M1: `fi_root_no_fixture_list_or_feature_in_src` passes at RED (unmarked guard); "holds no X" rows need a positive anchor and exit 0.
- RB2-M2: the drift-gate exemption must filter `committed` before both the name and the zipped content comparison (`m1_cli.rs:101–106`).
- RB2-N2: `ROOT_PROCEDURES`' RED stub (folded anyway: 13 empty pairs, FI-10 step 3).
- RA4-M1: `current`'s heading placement (folded in passing: right after the `tip = …` line).
- RA4-M2: "byte-unchanged" for `current` on K = 1 only, and `units`/`--for-spend` ids (folded in passing in D9 (b), (c)).
- RB4-M1: §3a's "none" count (fixed: 11).
- RB4-M2: D9's file list (fixed: `units.rs` and the printers, A11).
- RB4-M3: `fi_card_epoch0_addresses_unchanged` should parse the `address (` line's last token, as `address_of` does, so FI-4's D9 (c) does not break it; or add `fi1_cards.rs` to FI-4's ripple.
- RB4-M4: the K = 1 `card_seats` guard is a dispatch guard only; also assert its fields against `resolved_paths`, the TLV and `untied_possible_seats` directly.
- RB4-N1: §7 step 9's wording (fixed: `member` and `address` lines); "one of the 16" for `m11_address.rs:530` (fixed).
- RA5-M1: the `m7_common` oracle list omits `digest_of` (L266, the old digest preimage) and `PATH_CONVENTION_FLAG` (L45 = 9); `assert_matches_oracle` (`m7_identity.rs:144–152`) and `m8_chunks.rs:190` fail on a correct encoder until they follow (the GREEN net catches it).
- RA5-M3: for the spec thread: L10154 ("printed on every line") should exempt machine-readable stdout, naming the shape on the block heading or, under `--for-spend`, on stderr.
- RB5-M1: `upgrade --room` with `--shapes` (spec L10156–10157) could make an upgraded card K ≥ 2; then `uprun.rs:814–820`'s recipe needs (a) and a row. This plan keeps `upgrade` at K = 1.
- RB5-M2: the GREEN net's "oracle follows" class needs a criterion (body untouched); `m7_id_oracle_sweep` (`m7_identity.rs:968–969`) needs a body edit; L510's stale RED clause.
- RB5-M3: `m4_props.rs:61–70`'s decode fuzz writes 12 raw flag bits with the old successor position (`flags & !(1 << 6), 12`), outside the oracle list and A10.
- RB5-N1, RB5-N2, RA5-N1: cite corrections (fixed in passing).
- RA6-M1, RB6-M2: `export.rs:2654` is the per-seating `stem:` line (`fn stem`, L2645; printed at L2513–2516), not a per-shape spend line; the runnable-command definition does not see it. Print it per shape with `--shape <k>` and count it, or move it to "Not printers" with a `--shape SHAPE` placeholder.
- RA6-M2: the runnable-command definition's "next token is a card string" rejects a correct line that puts `--shape <k>` right after the verb.
- RA6-M3: `current_command`'s `migrating_lines` route (`handout.rs:1457`) is named as a printer but counted in no source.
- RA6-M4: D9 (b) keeps two human-readable headings (`md1 card:`, the policy heading) bare, against its own opening rule and beyond the filed spec-thread note.
- RA6-N1: "the spend lines, one per member, seating and shape" (D9 (a)) misdescribes `:2654`.
- RA6-N2: "on such a card" (D9 (a), export's tag) is undefined for an export over cards of mixed K.
- RB6-M1: the 26 re-laid raw `m4_*` vectors' "still refused for the reason its name gives" has no check; list each `decode.refusal` before and after in FI-1 GREEN (a change of kind is a FAIL), or pin name → `Error` kind in a codec row.
- RB6-N1, RB6-N2: cite corrections (fixed in passing: the `corpus_m4.rs` ranges; `handout.rs:145` in FI-4's files; the recipe span's own `--epoch`/`--slot` and its redirect).
- For the spec thread (RA4-I2): L10041's "`create` or a kit sheet" is narrower than the plan's (a), which covers every printed runnable `mr` command for a shape-k member.
- For the spec thread (RB3-I1): the spec's item (14) list of rows to re-quote (L9221, "the identity and layout rows (L493, L498, L568, L580, L581, L1292, L1755)") omits the 11 `m4_*` header-layout rows FI-1 re-quotes (TRACE L338, L339, L343, L355, L368, L369, L370, L442, L705, L1725, and `m4_hdr_prop_roundtrip`).

## 11. R0 fold maps

### R0 r1

| Finding | Change (plan section) |
|---|---|
| RA-I1, RB-I1, RB-I2 | D3 rewritten: shape 0's fields kept on `Header`; `more_shapes`, `room`, `s_total()`; FI-1a mechanical commit over 94 literals; R1 widened with sibling and bundle rows; `verify` per shape by ruling (D3a, FI-4) |
| RA-I2, RB-C1 | D8: room default in FI-1; address rule in FI-1 (8 files frozen, two `GOLDEN` rows moved by the script's index); Core rows at FI-1 and FI-11 (§7 step 9) |
| RA-I3 | D2 rewritten: `POINTER_PENDING` placeholder in position; whole texts tested from day one |
| RA-I4 | D7 shared constants; `fi_kits_creator_notes_t8_destroy_history_off_wipe_lines`; checklist destroy row [ptr] |
| RA-I5 | D9; `fi_shapes_display_id_beside_every_address_member_and_block`; the K = 1 signer-screen form in FI-8 |
| RA-I6 | `fi_checklist_t20_j8_heir_passphrase_seed_reexported_without_it` (FI-8, §5 F10) |
| RB-I3 | D11: stubs in every RED commit; FI-8 `Unengraved` literals |
| RB-I4 | D4 rewritten: JSON in `tests/vectors`, comparison row, `--check` gate, drift-gate exemption |
| RB-I5 | Phases reordered: mr root/child FI-3, shapes FI-4, stubs FI-5, `create --root` FI-6; label constant and heir plate print in FI-6 |
| RB-I6 | D10: m10a tails in `PUBLISHED_TEST_TAILS`; scan coverage explicit (A7) |
| RB-I7 | `fh_1` re-quoted in FI-10 (expectation) |
| RB-I8 | D2: `ptr`, `assert_text`, `POINTER_ROWS`, two gate rows; FI-10 RED counts every [ptr] row |
| RB-I9 | §3 discipline: re-quote and entry drop in one commit; §7 step 6 "0 new, 0 stale" every phase |
| RB-I10 | §3 discipline: TRACE rows per phase, per-phase whole-diff review; §7 step 7 counted against TRACE |
| RA-M1 | Folded with RA-I3 (the 7b row rewritten in the printed case) |
| RA-M6 | Same as RB-I9 |
| RB-M2 | A6 rewritten |
| RB-M3 | §6 `create_args(…, root_mode)`; FI-3 cards made without `--root` |
| RB-N1 | §6 cites `fold-I-B6-journeys.md` lines |
| Others | §10 |

### R0 r2

| Finding | Change (plan section) |
|---|---|
| RB2-I1 (RB-C1 partly) | §3a classifies every snapshot and source by the phase that moves it (A9); FI-1's address rule is per line, ids re-pinned; `fi_card_epoch0_addresses_unchanged` parses values, never files |
| RB2-I2 (RB-I2 partly) | FI-1a: fields added to `struct Header` itself; exactly the 14 full `mr_codec::Header` literals in 13 files, named; A8 is a classifier; `Unengraved` 5 literals |
| RB2-I3, RA2-I1 (RA-I1 partly) | O5 ruled "Check every seat": D3's `CardSeats` in `card.rs`, `SeatingCard` over it, `sibling.rs`/`history.rs` deviations, all in FI-1; the verify, sibling and history rows moved to FI-1 with seating, for seats only shape 1 and only shape 2 use, plus a one-shape guard; item (13) check: `hot.rs`, `exit_codes.rs`; erratum covers three files |
| RB2-I4, RA2-M1, RB2-M5 (RA-I5 partly) | D9 placement: id at the end of the `member` line, address lines byte-unchanged (both parsers valid, A9); FI-4 and FI-8 ripples in §3a; Core rows also at FI-4 |
| RB2-I5 | D4: seven cards, J4 as the K = 2 card, J1 K = 1, the two moving m15 cards (chains 66 and 68); `m15_offline.rs:317` rewritten in FI-1 with the room written in the test |
| RA2-M4, RB2-M3 | FI-10 RED count 52 |
| RB2-M4 | FI-4 drops `m11_fold_address_trailer_every_run`'s entry (L115); FI-11 expects 189 |
| RB2-N1 | §12: 16 re-quoted, 3 unchanged |
| RB2-N2 | FI-10 step 3: `ROOT_PROCEDURES` stub is 13 empty pairs |
| Others | §10 |

### R0 r3

| Finding | Change (plan section) |
|---|---|
| RA3-I1 | D3: `CardSeats` per case, K = 1 `of_descriptor` over shape 0 (today's values, convention or not), K ≥ 2 the convention; D4 card 2 (BIP 48 `upgrade`); both guard rows include it |
| RA3-I2 | D9 rewritten as three rules (a) command lines, (b) K ≥ 2 verb lines, (c) display id on every card (owner ruling 00:11 UTC); exact forms with the address last; parsers and pins that change; `fi_shapes_shape_flag_on_every_k2_line` and the new `fi_shapes_display_id_on_a_one_shape_card` with expected text; §3a FI-4 row |
| RB3-I1 (RB2-I1 partly) | FI-1 "Re-quoted (layout)": 11 rows with new expectations (A10); §3a FI-1 row adds `m4_header.rs`, `m4_props.rs` and the 37 `m4_*` vectors; §10 note for the spec thread; FI-11 PR-body note |
| RB3-I2 | D3: `has_fingerprints`, `keyed()` (step (a0)) and the L1530 untied list through `CardSeats`, merged over every shape; `sorted_groups` and stubs per shape in FI-5; row `fi_card_seating_keyed_seat_only_in_shape_1_pubkeys_tlv` |
| RB3-M1 | §3a FI-4 row: the 2 `decode` snapshots (and the 6 `current`) |
| RB3-M2 | D4: seven cards, numbered |
| RB3-M3 | D3: `card_seats()` infallible, stored on `Card`; `of_descriptor`'s signature; lands in FI-1a with K = 1 values |
| RB3-N1 | §1: 16 address-prefix sites in 7 files (14 of the `index 0` receive form) |
| RB3-N2, RA3-M1 | D9 no longer says "directly above": the id is in the address line itself and in the block's heading |
| A6 | already excludes the re-quoted bullets (`\([DPWOFVA]\)`); reproduces §12 |

### R0 r4

| Finding | Change (plan section) |
|---|---|
| RA4-I1 | D9 (b): human-readable lines only; machine-readable stdout enumerated (A11) and kept bare; the shape on the block heading or, for `--for-spend`, on stderr; row `fi_shapes_machine_output_stays_parseable_on_k2` |
| RA4-I2 | D9 (a): every runnable printed `mr member|address|current|units` command for a K ≥ 2 shape-k member, printers listed (A11); FI-4 files; row `fi_shapes_every_printed_mr_command_carries_its_shape`; §10 note for the spec thread |
| RB4-I1 (RB3-I1, RB2-I1 partly) | FI-1 "Old-layout oracles": `m4_common` `Raw::flags`/`Raw::bits`, `m7_common` `CLEARED_FLAGS`/`scan_header`/`set_id_header`, `corpus_m5.rs`, rewritten from the spec text; consumers expected to pass (A10b, 79); the net moved to GREEN's first full run; §3a FI-1 row; A10 fixed (`pub fn`, `*_common`, `corpus_m*`, wider regex) |
| RB4-I2 (RB3-I2 partly) | `fi_card_seating_keyed_seat_only_in_shape_1_pubkeys_tlv` moved to FI-5 with spec-correct plates (shape 1's stub); FI-5 files add `seating.rs` 949, 1091, 2193, 2282, 2365, 4283 and `plates.rs` 1042–1063 |
| RB4-M1, RB4-M2, RB4-N1, RA4-M1, RA4-M2 | fixed in passing (§10 lists them) |

### R0 r5

| Finding | Change (plan section) |
|---|---|
| RB5-I1 | FI-1 "Old-layout oracles": `corpus_m4.rs` `B::start` (L69–77) and its 26 raw vectors (L209–345), rewritten from the spec grammar, first (before `corpus_m5.rs`); "recomputed" dropped for them (FI-1 Files, A10's result, §3a) |
| RB5-I2 | `fi_shapes_shape_flag_on_every_k2_line`: "every other human-readable line (D9 (b))"; `member --as descriptor` named, its `receive:`/`change:` bare |
| RB5-I3 | D9 (a): "runnable command" defined; printers with their print counts; non-printers named; `fi_shapes_every_printed_mr_command_carries_its_shape` rewritten with exact per-source counts, `--shape` matched to the member's shape, kit sheets asserted at 0, one re-run per verb |
| RA5-M2 | D9 (a): export's spend-line tag gains the shape, `SPEND_LINE_HOW` names it; row `fi_shapes_export_spend_header_names_the_shape` |
| RA5-M4 | D9 (a): `DEADLINE_SPEND` names `--shape <k>` on K ≥ 2; row `fi_shapes_deadline_spend_names_the_shape` |
| RB5-N1, RB5-N2, RA5-N1 | cites fixed (`CardStubs::matched_by` L881; L338/L343/L447–449; `uprun.rs` and `plates.rs:966–968` out of (a)'s printers) |
| Others | §10 |

### R0 r6 (owner 01:21 UTC: fold RB6-I1 only; GREEN)

| Finding | Change (plan section) |
|---|---|
| RB6-I1 | §6 `j4d` (K = 2, epoch axis and absolute lock, exact args) and its K = 1 guard `j1d`; `create`'s `mr current` count, the deadline-refusal clauses and the `mr current` re-run of `fi_shapes_every_printed_mr_command_carries_its_shape`, `fi_shapes_deadline_spend_names_the_shape` and `fi_shapes_shape_flag_on_every_k2_line`'s `create`/kit clause run on J4d (counts 2, 2, 1, 1; J1d 1, 2, 1, 1) |
| RB6-N1, RB6-N2 | cites fixed in passing |
| Others | §10 |

## 12. Counts (A6 output, re-run after the fold)

New rows per phase: FI-1 30, FI-2 23, FI-3 40, FI-4 23, FI-5 7, FI-6 41,
FI-7 27, FI-8 17, FI-9 4, FI-10 18 (total 230). [ptr] rows: 38 (FI-3 3,
FI-6 12, FI-7 11, FI-8 7, FI-10 5). Guard rows: 9. Expected RED failures
per phase = new rows − guards; FI-10's = 18 + `fh_1` + 33 = 52.
Re-quoted and unchanged existing rows: 30 (27 re-quoted, `fh_1` and the
11 FI-1 layout rows included; 3 unchanged).

## Appendix A. Commands (re-runnable)

**A1. Line mapping `aed8ff0e` → HEAD.** Equal difflib blocks only:
```
python3 - aed8ff0e PATH:LINE[-LINE] … <<'EOF'
import sys, subprocess, difflib
base=sys.argv[1]
for arg in sys.argv[2:]:
    p,r=arg.rsplit(':',1); a,_,b=r.partition('-'); a=int(a); b=int(b or a)
    old=subprocess.run(['git','show',f'{base}:{p}'],capture_output=True,text=True).stdout.split('\n')
    new=open(p).read().split('\n'); m={}
    for t,i1,i2,j1,j2 in difflib.SequenceMatcher(None,old,new,autojunk=False).get_opcodes():
        if t=='equal': m.update({i1+k+1:j1+k+1 for k in range(i2-i1)})
    print(p,r,'->',m.get(a,'CHANGED'),m.get(b,'CHANGED'))
EOF
```

**A2. Facts.**
- `grep -n "SEAT_KEY_POINTER\|SEAT_KEY_PROCEDURE" crates/mr-codec/src/error.rs crates/mr-cli/src/main.rs`
- `grep -n "child's key at a cold seat\|the seed itself; a BIP-85" design/SPEC_refugium_mr1.md crates/mr-codec/src/error.rs design/TRACE_mr_v0_1.md`
- `sed -n '/\[dependencies\]/,/^\[/p' crates/mr-codec/Cargo.toml`
- `grep -nE "\bh\.[a-z_]+|policy_warnings|own_wallet" crates/mr-cli/src/verify.rs`
- `sed -n 544,548p crates/mr-cli/tests/fh_items.rs`
- `grep -rn "secret_line(" crates/mr-cli/src`

**A3. TRACE rows.**
```
for l in 493 498 568 569 580 581 725 862 1051 1169 1292 1755 2499 3290 3844 4017 4047 4062 4303 4325 4757; do sed -n "${l}p" design/TRACE_mr_v0_1.md | awk -F' \\| ' '{print $(NF-1)}'; done
```
Then `grep -n pr43_ms1_restore_note_language_placeholder design/TRACE_mr_v0_1.md`.

**A4. Procedures.**
- `grep -n "^#" design/PROCEDURES_refugium_root_mode.md`
- `awk 'NR>=103 && NR<1008' design/PROCEDURES_refugium_root_mode.md | grep -cE "§[0-9]"` → 37
- the same with `"\bT[0-9]+"` → 39
- the same with `"Pointed to by"` → 13
- the same with `UTC` → 2

**A5. Ripple.**
- `ls crates/mr-cli/tests/snapshots | wc -l` → 46
- `grep -l "never its ms1 string" crates/mr-cli/tests/snapshots/* | wc -l` → 12
- `grep -l 'restore it on the signer from its words' crates/mr-cli/tests/snapshots/*` → 2
- `grep -lE '\bmr1[02-9ac-hj-np-z]{20,}' crates/mr-cli/tests/snapshots/* | wc -l` → 18
- `grep -lE 'mr1[qpzry9x8gf2tvdw0s3jn54khce6mua7l]{20,}' crates/mr-codec/tests/vectors/* | wc -l` → 127 (of 438)
- `grep -lE '"mr1[qpzry9x8gf2tvdw0s3jn54khce6mua7l]{20,}' crates/*/tests/*.rs crates/*/tests/*/*.rs crates/*/src/*.rs | wc -l` → 11
- `grep -rlE '\b(tb1|bc1|bcrt1)[qp][qpzry9x8gf2tvdw0s3jn54khce6mua7l]{38,}' crates/*/tests` → 9
- `grep -lE "^member \(|member \([0-9]+, [0-9]+\)" crates/mr-cli/tests/snapshots/* | wc -l` → 23
- `grep -l "before the first deposit to this set" crates/mr-cli/tests/snapshots/* | wc -l` → 2
- `awk '/^const GOLDEN/,/^];/' crates/mr-cli/tests/m15_offline.rs | grep -E '"[0-9]+:[0-9]+"'`
- `python3 scripts/trace-quote-check.py`

**A6. Rows per phase, [ptr] and guard counts, and re-quoted/unchanged names.**
```
F=design/IMPLEMENTATION_PLAN_mr_fold_I.md
awk '/^### FI-/{p=$2} /^- `[a-z0-9_]+` \([DPWOFVA]\)/{n[p]++;t++} END{for(k in n) print k, n[k]; print "total",t}' $F | sort -V
grep -cE '^- `[a-z0-9_]+` \([DPWOFVA]\).*\[ptr\]' $F
grep -cE '^- `[a-z0-9_]+` \([DPWOFVA]\).*\(guard' $F
awk '/^\*\*(Re-quoted|Unchanged)/{f=1} /^(\*\*GREEN|### |\*\*Old-layout)/{f=0} f' $F | grep -oE '`(m[0-9]+[a-z]?_|jf|pr4|fh_)[a-z0-9_]+`' | sort -u | wc -l
```

**A7. Letter-A 24-word phrases.** Stdlib Python over `crates/*/tests/**`, `crates/*/src/**/*.rs`, the spec and TRACE. It finds every window of 24 English BIP-39 words with a valid checksum and word-1 index < 128, and prints the 237-bit tail and the files:
```
python3 - <<'EOF'
import re,glob,hashlib
W=re.findall(r'"([a-z]+)"',open('vendor/bip39/src/language/english.rs').read()); I={w:i for i,w in enumerate(W)}
fs=[f for g in('crates/*/tests/**/*','crates/*/src/**/*.rs') for f in glob.glob(g,recursive=True)]+['design/SPEC_refugium_mr1.md','design/TRACE_mr_v0_1.md']
seen={}
for f in fs:
    try: t=re.findall(r'[a-z]+',open(f,errors='ignore').read())
    except IsADirectoryError: continue
    for k in range(len(t)-23):
        w=t[k:k+24]
        if not all(x in I for x in w) or I[w[0]]>=128: continue
        b=''.join(format(I[x],'011b') for x in w); e=int(b[:256],2).to_bytes(32,'big')
        if format(hashlib.sha256(e).digest()[0],'08b')!=b[256:]: continue
        seen.setdefault(format(int(b[19:256],2),'060x'),set()).add(f)
for k,v in sorted(seen.items()): print(k,*sorted(v))
EOF
```
It prints 7 tails: 5 in `crates/mr-codec/tests/vectors/m10a_refuse_{passphrase_letter,passphrase_twice,seed_count}.json`, and 2 in the spec (the dice and pills roots).

**A8. Struct literals** (classifier: declaration, fn return type, `md_codec::` path, `..` update, full literal):
```
python3 - <<'EOF'
import re,glob,collections,sys
for name in ('Header','SeatingCard','Unengraved'):
    c=collections.Counter(); full=[]
    for f in sorted(glob.glob('crates/*/src/**/*.rs',recursive=True)+glob.glob('crates/*/tests/**/*.rs',recursive=True)):
        s=open(f).read()
        for m in re.finditer(r'(^|[^A-Za-z_:])((?:[A-Za-z_]+::)*)'+name+r' \{',s,re.M):
            pre=s[max(0,m.start()-40):m.start()+1]
            if re.search(r'(struct|impl|for)\s*$',pre): c['decl']+=1; continue
            if '->' in pre.split('\n')[-1]: c['fn-return']+=1; continue
            if 'md_codec' in m.group(2): c['md_codec']+=1; continue
            j=m.end(); d=1; dd=0; spread=False
            while d:
                ch=s[j]
                if ch in '{([': d+=1
                elif ch in '})]': d-=1
                if d==1 and s.startswith('..',j): spread=True
                j+=1
            if spread: c['update ..']+=1
            else: c['full']+=1; full.append(f"{f}:{s.count(chr(10),0,m.start())+1}")
    print(name,dict(c)); print(*full,sep='\n')
EOF
```
→ `Header`: 14 full in 13 files (listed in FI-1a), 62 `..`, 16 fn-return, 2 `md_codec`, 2 decl. `SeatingCard`: 3 full (`create/sibling.rs:521`, `corpus_m10a.rs:1482`, `seating.rs:102`). `Unengraved`: 5 full in 5 files (the sixth hit, `m9_guard.rs:781`, a return type).

**A9. §3a's sets** (`S=crates/mr-cli/tests/snapshots`, `T=$(ls crates/*/tests/*.rs crates/*/tests/*/*.rs)`, run under bash):
- FI-1 snapshots: `grep -liE 'set id|digest|\bmr1[02-9ac-hj-np-z]{20,}' $S/* | wc -l` → 28
- FI-4 snapshots: `grep -lE 'member \([0-9]+, [0-9]+\)' $S/* | wc -l` → 23; `grep -l "to this set, check" $S/*` → 2
- FI-8: `grep -l "register the policy on a signer" $S/* | wc -l` → 12; `grep -l "register the policy on a signer" $T` → 2
- FI-9/FI-10: `grep -l "never its ms1 string" $S/* | wc -l` → 12; `grep -l "restore it on the signer from its words" $S/*` → 2; `grep -lE "never its ms1 string|MS1_PLATE" $T` → 5; `grep -l "restore it on the signer from its words" $T` → 1
- none: `grep -LiE 'set id|digest|\bmr1[02-9ac-hj-np-z]{20,}|member \([0-9]+, [0-9]+\)|register the policy on a signer|to this set, check|never its ms1 string|restore it on the signer from its words' $S/*` → 17 (11 once the 6 `current_*`, which FI-4 moves, are taken out)
- FI-1 sources: `grep -lE '\[card [0-9a-f]{8}\]' $T` → 4; `grep -lE '"[0-9a-f]{16}"|(set id|digest): [0-9a-f]{16}' $T` → 17
- FI-4 sources: `grep -lE '"member \(|member \(\{|starts_with\("address \(|"address \(' crates/mr-cli/tests/*.rs crates/mr-cli/tests/*/*.rs | wc -l` → 29
- parsers: `grep -nE 'strip_prefix\(.*address \(|address \(\{kind\}|rsplit\(' crates/mr-cli/tests/m14_common/mod.rs crates/mr-cli/tests/m15_offline.rs`; `grep -nE '(==|assert_eq!\()[^;]*"member \(' $T` → no whole-line `member` pin
- e ≥ 1 chain pins: `grep -lE "chain (6[4-9]|[1-9][0-9]{2,})|chain [2-9][0-9]?," $T` → 4 (room-0 `Fx` cards)
- FI-4 additions: `ls $S | grep -c current` → 6; `grep -L 'member (' $S/*decode*` → `m11_golden__decode_oh_shift`, `gs__decode_marked_out` (and the stderr `gs__decode_marked_err`); `grep -rnE '"address \((receive|change), index [0-9]+\): |address \(\{kind\}, index' crates/mr-cli/tests --include='*.rs' | awk -F: '{print $1}' | sort | uniq -c` → 17 in 8 files (`m15_offline.rs` 1); `grep -rnF 'address (receive, index 0): ' crates/mr-cli/tests --include='*.rs' | wc -l` → 14; `grep -rlE 'epoch \{e\}\\n|: epoch [0-9]+\\n' $T` → `m11_current.rs`, `jf_items.rs` (6 pins)
- seating's shape-0 reads: `grep -n "self.descriptor\|card.descriptor\|untied_possible_seats(" crates/mr-codec/src/seating.rs`

**A10. Header-layout rows, oracles and vectors the flag regrouping moves.**
```
python3 - <<'EOF'
import re,glob
fs=sorted(glob.glob('crates/mr-codec/tests/*.rs')+glob.glob('crates/mr-codec/tests/*_common/mod.rs')+glob.glob('crates/mr-codec/src/corpus_m*.rs'))
pat=re.compile(r'FLAG_COUNT|flag::[A-Z_]+|VB \+ [0-9]|\bflags\(\)|SET_ID_CLEARED_FLAGS|CLEARED_FLAGS|\[bool; 12\]|\[false; 12\]|B::start')
for f in fs:
    cur=None; hits={}
    for i,l in enumerate(open(f).read().split('\n'),1):
        m=re.match(r'\s*(pub )?(const )?fn ([a-z0-9_]+)',l) or re.match(r'\s*pub const ([A-Z_]+)',l)
        if m: cur=m.group(m.lastindex)
        if pat.search(l): hits.setdefault(cur or '<top>',[]).append(i)
    if hits: print(f, {k:v[:4] for k,v in hits.items()})
EOF
ls crates/mr-codec/tests/vectors | grep -c '^m4_'                                                   # 38
grep -LE 'mr1[qpzry9x8gf2tvdw0s3jn54khce6mua7l]{20,}' crates/mr-codec/tests/vectors/m4_* | wc -l    # 37
```
→ `corpus_m4.rs` (top L73, inside `B::start` L69–77; `vectors` L209, L224, L226, L231: the raw vectors rewritten in FI-1, RB5-I1); `corpus_m5.rs` `rows_prefix` [205], `vectors` [242]; `m4_common/mod.rs` `flags` [216], `bits` [240, 287]; `m4_header.rs` the 10 re-quoted rows; `m4_props.rs` `m4_hdr_prop_roundtrip` [395]; `m7_common/mod.rs` `CLEARED_FLAGS` [42], [127] (`HeaderScan.flags`, attributed to the preceding `varint`), `scan_header` [138], `set_id_header` [294]; `m7_identity.rs` `m7_id_oracle_sweep` [968]. TRACE lines: `for r in <rows>; do grep -nE "\| $r \|" design/TRACE_mr_v0_1.md; done`.

**A10b. Consumers of the oracles** (direct callers):
```
python3 - <<'EOF'
import re,glob
pat=re.compile(r'\b(pin|refused|raw_rows|header_bits|oracle|scan_header|set_id_header)\(|Raw \{')
for f in sorted(glob.glob('crates/mr-codec/tests/*.rs')):
    cur=None; fns=set()
    for l in open(f).read().split('\n'):
        m=re.match(r'\s*(pub )?fn ([a-z0-9_]+)',l)
        if m: cur=m.group(2)
        if cur and pat.search(l) and not re.match(r'\s*(pub )?fn ',l): fns.add(cur)
    if fns: print(f.split('/')[-1],len(fns))
EOF
```
→ `m4_header.rs` 46, `m4_props.rs` 1, `m5_fold.rs` 1, `m5_props.rs` 1, `m5_rows.rs` 15, `m7_identity.rs` 3, `m7_props.rs` 2, `m8_chunks.rs` 9, `m8_props.rs` 1: 79.

**A11. Printed `mr` commands and machine-readable stdout.**
- `grep -rnE '`?mr (member|address|current|units)\b' crates/mr-codec/src crates/mr-cli/src --include='*.rs' | grep -vE ':\s*//' | grep -E 'format!|"'` → 34 sites in 15 files; the runnable templates are D9 (a)'s list, the rest prose.
- `grep -n "output\.\(push\|extend\)" crates/mr-cli/src/member.rs` → L328 (JSON), L330–331, L338, L343, L447–449 (machine-readable), L337 and L446 (their headings): D9 (b)'s list.
- `grep -rn "current_command(\|deadline_current_line(" crates/*/src | grep -v "pub fn"` → `address.rs:188`, `member.rs:192`, `handout.rs:268`, `:1457`; `grep -n "call.head" crates/mr-codec/src/handout.rs` → L1129, L1203.
