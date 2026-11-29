# FIX: sec-record-plates-checks (`api::record_plates` refuses a record whose fingerprint no seat at its path declares)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-23. Class: funds path (a plate that is not the card's, returned at
Ok). Track: small (no new flag, type, command or public API; five new refusal texts of an existing call; no `mr` or
`mr-gui` printed text changes). Base: origin/master 9956e5923; every line number below is at that base.

## 1. Rows this closes, and what it leaves

| Row (coordinator `reports/security-sweep/grade/routing.md`) | Grade | What this FIX does |
|---|---|---|
| record-plates-fp-source-and-wrong-network (fingerprint half) | I | closes it: a record that satisfies no seat at its path (spec §4) is refused, never minted |
| record-plates-fp-source-and-wrong-network (network half) | I | NOT this FIX's: see section 7 (STOP) |
| mr-record-plates-fp-and-network-not-checked | DROP (duplicate) | as the row above |

FOLLOWUPS lines: `s1 M-1 record-plates-fp-source` (design/FOLLOWUPS.md:9530) is closed by this FIX's GREEN. `s1 M-4
record-plates-network-hint` (:9533) stays open (section 7). No FOLLOWUPS line is added in the PR; the close line is
direct-pushed after the merge.

## 2. Defect

`crates/mr-codec/src/api.rs:286-322`: for a `[fingerprint/path]xpub` record at a seat path of the card,
`record_plates` calls `plates::record_mint` (`crates/mr-codec/src/plates.rs:2589-2607`), which mints with the record's
own fingerprint (`k.fingerprint`) on a card with fingerprints, with no comparison against the fingerprint the card
declares for the seat(s) at that path. A record carrying another fingerprint (another wallet's record, or the seat's
seed exported without its passphrase) gets a plate at Ok (code 0; section 6 shows the Ok at this base); the grading
report (coordinator `agent-reports/grade-security-sweep-mr-1.md` #11, at 42175d8f5) found `export` then accepts that
plate and only `verify` refuses it (not re-run here). The kit's printed `mk encode` line
(`app/create/kitrun.rs:552-556`, `mk_encode_cmd`, from `PlateKey.fingerprint`, "The master fingerprint, when the card
declares fingerprints", L546) uses the card's declared fingerprint, so the two differ.

Minting with the card's fingerprint instead (the routing row's alternative) is ruled out by the mr spec: a key re-minted
with the card's fingerprint "passed `verify` and gave `address` another wallet" (`design/SPEC_refugium_mr1.md`
L6460-6467, J8 repro 1), and the seating rule's refusal never re-mints (`plates.rs:1544-1548`, "the card's
fingerprint copied onto another key would launder it"). So the fix is a refusal, as every `mr` verb already refuses
the same record (`SPEC_refugium_mr1.md` L13030-13041, "a plate or record whose fingerprint no seat at its path
declares is refused outside the recovery verbs"). Funds risk exists (a plate of another key at a seat), so Brian's
warn-and-proceed ruling does not apply.

## 3. Rule (spec delta)

`design/SPEC_mr_codec_api.md` §3.11.

(a) The doc comment (L1289-1294), its sentence "Refuses as `export` reads the card and the keys, and a record at no
seat path of the card." becomes:

"Refuses as `export` reads the card and the keys, a record at no seat path of the card, and a record that satisfies
no seat at its path (spec §4); never puts the card's fingerprint on a record."

The same change is made to the doc comment of `api::record_plates` (`crates/mr-codec/src/api.rs:280-285`).

(b) After the paragraph on `plates::record_mint` (L1296-1300), add:

"Before minting a record's plate, the call checks it against the seats at its path. A record that satisfies (spec
§4) at least one seat at its path is minted as before. A seat that declares no fingerprint is satisfied by any record
at its path, so a card without fingerprints checks nothing. A record that satisfies none of them is refused (code 1),
with no plate for any key, and the records are checked one at a time in the order given, each against the off-seat rule, then the seats at its
path, then its `@i=` seat, so the first record any check refuses decides the message; a record bound `@i=` is checked
against seat @i: where the card has no seat @i it is refused (code 1) with `record k: it is bound to seat @i,
but this card has no seat @i`, and where it does not satisfy seat @i (spec §4) it is refused (code 1) with `record k:
it is bound to seat @i, but it does not satisfy seat @i (<why>)`, where <why> is the `why` field of the
`Error::BindingNotSatisfying` that `plates::check_satisfies_in(k, <seat @i's slot>, <every slot>, None)` returns (its
`tail`, the seat-key pointer that names `mr --help`, is not used). This check runs after the check above, so a record
that satisfies no seat at its path gets the text below. The message of the check above is, for record k (its 1-based position among the keys) carrying fingerprint F
at path P (written `m/...`, as `mr` writes paths):

- where a seat at P declares `00000000` (seat i the lowest such): `record k: at seat @i's path P it carries
  fingerprint F, and the card declares master fingerprint 00000000 for seat @i: give it as `[00000000/Q]XPUB`, the
  record its signer exports at P with 00000000 in place of its fingerprint` (Q is P without its leading `m/`);
- else, where one seat i is at P and declares C: `record k: at seat @i's path P it carries fingerprint F, but the card
  declares C for seat @i: most likely another wallet's record, or the seat's seed exported without its passphrase`;
- else (several seats at P, none declaring `00000000`): `record k: it carries fingerprint F, which no seat at P
  declares (@i C, @j D): most likely another wallet's record, or the seat's seed exported without its passphrase`,
  the list giving each seat at P that declares a fingerprint, in seat order, `@<seat> <fingerprint>`, joined by `, `.

An mk1 plate given passes unchanged, as before (`export` and `verify` check it). The off-seat refusal (`record k: it
is at no seat path of this card`) comes first for a record at no seat path."

(c) The rows table (L1304-1310) gains the eight rows of section 4, RED column "`FAIL`: ..." as in section 4.

`mr`'s printed text does not change; no toolkit manual change (no `mr`/`md-cli` flag or printed text changes;
`grep -rln record_plates mnemonic-toolkit/docs/manual/src` is empty). The texts reach a holder only through mr-gui's
Create finish note (`refugium-view/src/create/finish.rs:52-62` maps `Failure.message` to the note); the finish passes
the Mint's own keys, whose fingerprints are the card's, so that path does not reach them in normal use.

## 4. Rows (TRACE rows: the Rule cell is binding)

TRACE: `design/TRACE_mr_v0_1.md`, table "Record plates" (L7940-7950): eight rows, Spec § `API §3.11`, Kind A, Phase
APIRP, each Rule cell = the GREEN column below. The intro sentence of the table (L7942) becomes "codec rows, in
`crates/mr-codec/tests/api_record_plates.rs`, and rows in `crates/mr-cli/tests/jf8_d_items.rs`, `jf_items.rs` and
`jf7_importants.rs`" (also closes FOLLOWUPS :9573 M1's gap).

| Row | File, fixture | RED on origin/master (run, section 6) | GREEN | Mutant it catches |
|---|---|---|---|---|
| `api_record_plates_refuse_foreign_fingerprint_record` | mr-codec `tests/api_record_plates.rs`; `CARD`, `REC0` with `9a6a2580` replaced by `deadbeef` | `FAIL`: `Ok([...mk1 plate...])` | `Err((1, "record 1: at seat @0's path m/270028'/1'/0' it carries fingerprint deadbeef, but the card declares 9a6a2580 for seat @0: most likely another wallet's record, or the seat's seed exported without its passphrase"))` | mint with `sc.fingerprint(seat)` (gives Ok); no check (today) |
| `api_record_plates_refuse_real_fingerprint_on_zero_seat` | mr-cli `tests/jf_items.rs`; `zero_fp_card()`, the record `[<F>/<Q>]<X>` with F = `c.owners[0].seed()`'s master fingerprint, Q = `c.path(0)` parsed, X = its `xpub_at(Q, Testnet)` (as `zero_fp_card` builds its plate; `c.record(0)` is the `00000000` record) | `FAIL`: `Ok(...)` | `Err((1, "record 1: at seat @0's path m/270028'/1'/0' it carries fingerprint f422b5bc, and the card declares master fingerprint 00000000 for seat @0: give it as `[00000000/270028'/1'/0']XPUB`, the record its signer exports at m/270028'/1'/0' with 00000000 in place of its fingerprint"))` | a check that ignores `00000000` (gives the second text) |
| `api_record_plates_zero_record_on_zero_seat_mints` (guard) | mr-cli `tests/jf_items.rs`; `zero_fp_card()`, `c.record(0)` (the `00000000` record) | PASS (guard) | `Ok`, one plate whose mk1 origin fingerprint is `00000000` | a check that refuses every record at a `00000000` seat |
| `api_record_plates_refuse_foreign_fingerprint_shared_path` | mr-cli `tests/jf7_importants.rs`; `keyed_shared()`, `foreign_record(&fx, 1)` | `FAIL`: `Ok(...)` | `Err((1, "record 1: it carries fingerprint ce2c74e7, which no seat at m/48'/1'/0'/2' declares (@0 5bd0c5f2, @1 59ead534, @2 55b5e34b): most likely another wallet's record, or the seat's seed exported without its passphrase"))` (the card's three seats all at m/48'/1'/0'/2', fingerprints as `mr decode` of the fixture card prints them: `seat fingerprints (the Fingerprints TLV): @0 5bd0c5f2, @1 59ead534, @2 55b5e34b`) | a check against the lowest seat at the path only (gives the one-seat text) |
| `api_record_plates_refuse_misbound_record` | mr-codec `tests/api_record_plates.rs`; `CARD`, `REC0` with `@0=` replaced by `@1=` | `FAIL`: `Ok(["@1=mk1qpe88w..."])` | `Err((1, "record 1: it is bound to seat @1, but it does not satisfy seat @1 (its path is m/270028'/1'/0', the seat's m/270028'/1'/1')"))` | binding not checked (today) |
| `api_record_plates_refuse_misbound_shared_path` | mr-cli `tests/jf7_importants.rs`; `keyed_shared()`, `format!("@0={}", fx.record(1))` | `FAIL`: `Ok(["@0=mk1qpu0hu..."])` | `Err((1, "record 1: it is bound to seat @0, but it does not satisfy seat @0 (the card declares fingerprint 5bd0c5f2 for it; record 1 carries fingerprint 59ead534, which the card declares for seat @1)"))` | a check of the path only |
| `api_record_plates_refuse_binding_to_no_seat` | mr-codec `tests/api_record_plates.rs`; `CARD`, `REC0` with `@0=` replaced by `@7=` | `FAIL`: `Ok(["@7=mk1qpe88w..."])` | `Err((1, "record 1: it is bound to seat @7, but this card has no seat @7"))` | `slots[i]` indexed without a bound check (panics) |
| `api_record_plates_shared_path_own_record_mints` (guard) | mr-cli `tests/jf7_importants.rs`; `keyed_shared()`, `fx.record(1)` | PASS (guard) | `Ok`, one plate | a check against the lowest seat at the path only (refuses seat @1's own record) |

Existing rows unchanged and still GREEN: `api_record_plates_match_mk_encode`, `_keep_plates`,
`_refuse_off_seat_record`, `_export_with_seat_checks`, `_no_fingerprints_card_mints_privacy_preserving` (a card without
fingerprints: no check), `api_member_policy_from_record_plates`. The fingerprints in the two mr-cli rows' texts are the
fixtures' values in the RED run (section 6); the rows compare the whole message.

## 5. Tests that change

None of the existing tests changes. refugium-wallet's callers (`crates/mr-gui/tests/scp_create_finish.rs:468-473`,
`w2_sitting_wiring.rs:1195-1214`) pass the Mint's own keys and stay GREEN at the mr-codec pin bump.

## 6. RED rows as run on origin/master 9956e5923

Probes: the three refusal rows with their GREEN assertion, the two guards as calls printed beside them, run with
`cargo nextest run --locked --build-jobs 4 -j 4 -p mr-codec -p mr-cli -E 'test(/api_record_plates_refuse_/)'
--no-fail-fast` (toolchain 1.85.0, private target dir). The probe diff is not committed (the builder writes the rows).
Results, verbatim from the run log:

R1 `api_record_plates_refuse_foreign_fingerprint_record`: FAIL

    assertion `left == right` failed
      left: Ok(["@0=mk1qp2c9hpqqsqs464zat02m0h0lcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7pcgycnwfl3gdcsk mk1qp2c9hppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft54vzmcacyu89acxvntqzhey"])
     right: Err((1, "record 1: at seat @0's path m/270028'/1'/0' it carries fingerprint deadbeef, but the card declares 9a6a2580 for seat @0: most likely another wallet's record, or the seat's seed exported without its passphrase"))

R2 `api_record_plates_refuse_real_fingerprint_on_zero_seat`: FAIL (the plate carries `f422b5bc` at a seat the card
declares `00000000` for)

    PROBE record: [f422b5bc/270028'/1'/0']tpubDCDUUaCzmJGyctuK4uyBnXxisFq32rYLtwnuGFekBSQAzfBk5C8KtvjctpLTKWr4o8yGXRb5cbcdN6LGrH5eftHezZGjGB9bA3A45CpBgrm; path m/270028'/1'/0'
    PROBE got Ok(["mk1qpe0dwpqqsqs464zat6z9ddulcpue0vssqygrqyqsqygpqyqsqyqgdv8euvlkf8q22mdqc4l72agj95ghcpqlv5m4kmn68exufkpdxnfmudf mk1qpe0dwppg5es4jy3rdfhjqn5ywwpfyczpp2s7fup5slactxu06tcr0a5qfyhfz0r7k9s8y0j2a6q8wutfj0vhkhzfgdguvp5dx38m032n"])

Guard `api_record_plates_zero_record_on_zero_seat_mints`: Ok today and after (its plate carries `00000000`, the
`qqqqqqqq` run in its first string)

    PROBE zero record: [00000000/270028'/1'/0']tpubDCDUUaCzmJGyctuK4uyBnXxisFq32rYLtwnuGFekBSQAzfBk5C8KtvjctpLTKWr4o8yGXRb5cbcdN6LGrH5eftHezZGjGB9bA3A45CpBgrm
    PROBE zero got Ok(["mk1qp02a8pqqsqs464zagqqqqqqlcpue0vssqygrqyqsqygpqyqsqyqgdv8euvlkf8q22mdqc4l72agj95ghcpqlv5m4kmn66rvgf7ztdfdx8sm mk1qp02a8ppg5es4jy3rdfhjqn5ywwpfyczpp2s7fup5slactxu06tcr0a5qfyhfz0r7k9s8y0j2a6q8wutfj084wnjuyrq0ng4u70yyav4u"])

R3 `api_record_plates_refuse_foreign_fingerprint_shared_path`: FAIL

    PROBE record: [ce2c74e7/48'/1'/0'/2']tpubDE9vHdG4EsZX5FfTdHStY1KLBM77uTkU7RBDjQQVjWJGRTAbMixLGyKMM7wjQH67QNshSpk5nDHgyVZM6A1f8pAReh27b2t6Wxqa2NJrbyc; path 48'/1'/0'/2'
    PROBE got Ok(["mk1qpav57pqqsqlfe2t0t8zca88z5zrtp70yxlgtjhzls5yrnugv46ev8pk98v6yg5jk4n8p09l88w2h8sqyyf76f322qpyjxrhf0fqj67fk547 mk1qpav57ppge9q2n44d5c39h4fz270jfhha657rsd0z3k66yargx7wslwzl84jnclgm3axvyzz0svxu"])

Guard `api_record_plates_shared_path_own_record_mints`: Ok today and after

    PROBE own got Ok(["mk1qpu0hupqqsqlfe2t0fv744f5z5zrtp70p7rfqfwkszm79g88w0hjhu9s90pes5ydccucuqsqgyeptsv738arnmg93vpjzm2cg0kk2xg4nr8a mk1qpu0huppnylt00232sx2q8njar5mj3cpd9vm5upzk5hu7z5gsst6s86m5m37l3c3xwxj5en50xacp"])

R4 `api_record_plates_refuse_misbound_record`, R5 `api_record_plates_refuse_misbound_shared_path`, R6
`api_record_plates_refuse_binding_to_no_seat` (rows written as section 4 prints them, run on 9956e5923 by the fold,
`-E 'test(/api_record_plates_refuse_(misbound|binding)/)'`): all three FAIL with `left: Ok(["@1=mk1qpe88w...` (R4),
`Ok(["@0=mk1qpu0hu...` (R5), `Ok(["@7=mk1qpe88w...` (R6) against the printed `Err` as `right`; with the review's patch
applied (the fingerprint check plus the bound-seat check) the three and the existing `api_record_plates_` rows PASS.

Control in the same run: `api_record_plates_refuse_off_seat_record` PASS.

Gate after GREEN: `cargo nextest run --locked -p mr-codec -p mr-cli -E 'test(/api_record_plates_/)'` runs 13 rows
(the 5 it lists at this base, counted with `cargo nextest list` and that filter, four in api_record_plates.rs and one in
jf8_d_items.rs, plus the 8 of section 4; it does not match `api_member_policy_from_record_plates`), all PASS; then the
repo's full CI.

## 7. Not this FIX: the network half (STOP)

The routing row's second half ("refuses or warns on a record whose xpub version is not the card network's; keep the
`read_card` coin warning") is left. The network spec (mnemonic-toolkit `spec/network-rule` 2a534699) owns its form
but not its behaviour:

- `SPEC_network_rule_mr.md` unit 8c turns `read_card`'s coin-type warning into a typed SOFT refusal (`card.rs`), which
  `record_plates`' `read_card(...)?` will return; that sub-part needs no work here.
- `SPEC_network_rule.md` N13 sorts other-class records for the verbs `export`, `verify`, `address`, `member` only;
  `SPEC_network_rule_codecs_gui.md` §6.2 lists `record_plates` among the api calls that must put no network text in a
  `Failure` message (typed `FailureKind::NetworkMismatch` instead). Neither says what `record_plates` does with a
  record of the other class (FOLLOWUPS :9533 reports that today a mainnet xpub record on a signet card is minted; not re-run here).

Any text this FIX gave that case would break §6.2 once unit 8c lands, and `FailureKind::NetworkMismatch` does not exist
on master. The owner of that point is the network spec (a `record_plates` leg in unit 8c); see the author report.

Coordinator ruling (2026-11-24): the network half is out of this FIX and becomes a `record_plates` leg of network Spec C
unit 8c (a typed `FailureKind::NetworkMismatch` refusal, no plate, whose version check runs before the off-seat check).

## 8. WORDING_REVIEW row proposals (appended to `design/WORDING_REVIEW.md` by direct push after the merge; not in the PR)

### FIX sec-record-plates-checks (5 wordings, RPC-W1 to RPC-W5; one line each; Claude Opus 5.5 claude-opus-5-5, 2026-11-23)

- **RPC-W1** (`api::record_plates` refusal, a record at a seat declaring `00000000`; reaches a holder only as mr-gui's Create finish note; design/FIX_sec_record_plates_checks.md §3(b); wording decided by the FIX author from `mr upgrade`'s binding text, `plates.rs:1304-1308`; status: PROPOSED): > record <k>: at seat @<i>'s path <P> it carries fingerprint <F>, and the card declares master fingerprint 00000000 for seat @<i>: give it as `[00000000/<Q>]XPUB`, the record its signer exports at <P> with 00000000 in place of its fingerprint
- **RPC-W2** (the same call, one seat at the path; same source and status; wording from the seating rule's text, `SPEC_refugium_mr1.md` L13037-13040, without its seat-check and pointer clauses, which this call has no input for): > record <k>: at seat @<i>'s path <P> it carries fingerprint <F>, but the card declares <C> for seat @<i>: most likely another wallet's record, or the seat's seed exported without its passphrase
- **RPC-W3** (the same call, several seats at the path; same source and status; wording from `plates.rs:1573-1574`): > record <k>: it carries fingerprint <F>, which no seat at <P> declares (@<i> <C>, @<j> <D>): most likely another wallet's record, or the seat's seed exported without its passphrase
- **RPC-W4** (the same call, a record bound `@i=` where the card has no seat @i; same source and status; wording decided by the FIX reviewer, review r1 I-1, P-2 option (a)): > record <k>: it is bound to seat @<i>, but this card has no seat @<i>
- **RPC-W5** (the same call, a record bound `@i=` that does not satisfy seat @i; same source and status; <why> is the `why` of `Error::BindingNotSatisfying` from `plates::check_satisfies_in`, without its pointer): > record <k>: it is bound to seat @<i>, but it does not satisfy seat @<i> (<why>)
