# JF7 build: spec PR 59 (R7-2 and the R7-1 reconcile)

Implementer report, 2026-10-06. Branch `jf7-importants` (refugium worktree
`mnemonic-refugium-jf7i`), toolkit branch `jf7-importants` (worktree
`tk-worktrees/jf7i`). Nothing pushed.

## Commits

| Repo | Sha | What |
|---|---|---|
| refugium | `ac9a5584` | merge of `origin/master` `a18bc665` (spec PR 59); spec and review reports only, no conflict, no TRACE count touched; gate green (3085 run, 3085 passed) |
| refugium | `139f4ef0` | RED: 22 rows (17 `jf7_r72_`, 5 `jf7_r71_`), stubs `render::seat_check_over`, `seatcheck::resolve(.., leave_out)` |
| refugium | `3a547181` | GREEN: R7-2 and the R7-1 reconcile, re-pins (vectors, snapshots, rows) |
| refugium | `4b7bebfa` | TRACE (JF7 68 to 90, Total 2,409 to 2,431), errata E57 two subsections, FOLLOWUPS |
| toolkit | `02f78448` | manual `45-mr.md` in lockstep; `make lint` exit 0 |
| refugium | this report's commit | this file |

## Gates

- `mr-gate` at the head: fmt 0, nextest 0 (**3107 run: 3107 passed, 31
  skipped**), doctest 0, clippy 0, rustdoc 0, vendor 0.
- Core rows (`scripts/regtest-spend/run.sh`, Core 31.1 from the nix store):
  **31 run: 31 passed**.
- The 22 new rows by name (`-E 'test(/^jf7_r7[12]_/)'`): 22 passed; TRACE
  lists 22.
- `mr vectors --out` + `diff -r crates/mr-codec/tests/vectors`: empty (438
  files with the manifest).
- Toolkit `make lint` (MR_BIN = this build): exit 0.

## The construction, machine-checked

`render::seat_check_over(set_id, i, keys)`: key half = SHA-256("mr1/sc-key"
‖ set id (8) ‖ i (1) ‖ cc_i (32) ‖ key_i (33))[..8]; wallet half =
SHA-256("mr1/sc-wallet" ‖ set id ‖ i ‖ n ‖ every seat's cc ‖ key, stored
order)[..8]; `sc:` + 32 lower-case hex in eight groups, key half first. Before
coding, every value of the spec's §7 `member` vector list was recomputed with
Python `hashlib` from the spec's bytes (BIP 32 TV1-3 master chain codes and
keys, as the spec lists them): @0/@1/@2 `fe28-2294-…-902f`,
`5d5a-945b-…-da99`, `47a4-fda6-…-94f9`; set id `…7c` `b51c-…-15b7`; swapped
entries/keys, changed chain code, and the must-not values (`0e996e00…`,
`6b31b1a3…`, `3447ef57…`, `d3f57d6c628c99c41d6c`) all reproduced. The
library reproduces them (`jf7_r72_seat_check_spec_vectors`,
`jf7_r72_seat_check_halves_follow_the_keys`); "master key" = the BIP 32
master xpub's chain code and compressed key; no disagreement arose. The test
helper `m11_common::sc_at` implements the construction separately from
mr-codec, and every re-pinned value in the CLI rows is computed by it from
fixture keys.

## RED evidence (`139f4ef0`, 22 of 22 failing)

| Row | Failed because |
|---|---|
| `jf7_r72_seat_check_spec_vectors`, `jf7_r72_seat_check_halves_follow_the_keys` | the stub returned the one-key value (left != right at the first value) |
| `jf7_r72_former_form_refused_before_a_shared_prefix` | the shared-prefix refusal, not the former-form one |
| `jf7_r72_wrong_family_value_refused_by_wallet_half`, `…_foreign_plate_refused_by_key_half_beside_correct_plate`, `…_keyed_seat_value_beside_wrong_key_not_called_wrong`, `…_export_try_seatings_drops_differing_candidates`, `…_export_all_dropped_forged_key_ending`, `…_export_single_candidate_refused_by_half`, `jf7_r71_disputed_seat_tied_by_value` | a 32-hex value was the parser's usage error (exit 2, not the expected 0/1 and text) |
| `jf7_r72_seat_check_value_is_32_hex` | the same usage error for a valid 32-hex value |
| `jf7_r72_verify_partly_keyed_card_alone_prints_no_seat_check` | no "no seat check printed" line |
| `jf7_r72_former_form_values_refused_never_compared` | no former-form refusal (20 hex compared as a value) |
| `jf7_r72_untied_refusal_names_reprint_and_own_seed` | the old untied refusal text |
| `jf7_r72_kit_notes_values_cover_every_seat` | the kit values were one-key values |
| `jf7_r72_seed_kit_of_no_fingerprints_card_gets_passphrase_note` | no §1a values note (fixture fixed before the RED was recorded: `--accept-typed-letter`) |
| `jf7_r72_checklist_and_verify_ending_give_every_seat_key` | the old checklist step (no `--seeds`) |
| `jf7_r72_member_policy_and_verify_print_wallet_seat_checks` | `--as policy` printed the one-key value |
| `jf7_r71_fingerprint_mismatch_refusal_spec_text` | the old remedy (causes, "before any re-mint: only if they match, re-mint …") |
| `jf7_r71_fingerprintless_plate_texts` | the old fingerprint-less remedy |
| `jf7_r71_against_template_only_warns_before_untied_line` | no warning before the untied line |
| `jf7_r71_against_fingerprint_only_line` | the bare "verify: passed" |

## Spec vs built (R7-1/R7-3/R7-4/R7-5), and what changed

Full text in errata E57 "Spec PR 59 build: R7-1 reconcile". In short:
1. Fingerprint-mismatch refusal: built re-mint-after-comparison (owner
   choice 2) → spec's causes, comparison at the seat beside the run's other
   keys, halves reading, "ask the holder"; no re-mint; the "needs every
   seat's key: rerun with seat @j's plate or seed" variant added.
2. Several seats on one path: built gave causes and comparison → spec: no
   remedy.
3. Fingerprint-less plate: `verify` text now the spec's verbatim; the other
   verbs' arm adapted to the same wording (no spec text: spec-thread item).
4. Untied refusal: own-seed clause, re-print clause, the
   `--seeds KIT_SEEDS --keys KIT_PLATES "HEIR_RECORD"` command; the E57 r1
   M2 device-record parenthesis dropped (the spec has none there). R7-8's
   `[00000000/PATH]XPUB` clause kept as a build-side addition.
5. `verify` untied ending: the spec's sealed-heir command.
6. R7-3: "tied by `--seat-check` (fingerprint-disputed)" was not built;
   added.
7. R7-5: owner choice 5 (untied line wins, qualification dropped) →
   qualification as a warning before the untied line; the fingerprint-only
   line (review r233 M-4) added.
8. R7-4 and R7-1 (a), (b): matched; unchanged.

## Re-pins

- Vectors: `m3_render_seat_check_vec_bip32_tv1` (new content: the spec's
  three-seat card), `m10a_seat_policy_vec_{dropped_seat_refused,
  fully_keyed_2of3, signet_tpub}` (`seat_check` fields, all-zero corpus set
  id), `manifest.json` (the vector's trace row). Intended, all.
- Snapshots, via `MR_R5_BASELINE_BIN`/`MR_PE_BASELINE_BIN`/`INSTA_UPDATE`
  set to the new `mr`, every diff line read: m11_golden 6, m12_golden 4
  (values to 32 hex; `export_try_seatings` also the undecided lines without
  value and the "no seat check printed" line), m13a_fold_r5 10 and pe 1
  (the checklist step).
- Rows: listed in errata E57 "R7-2" (per-half texts, untied refusal and
  ending helpers, remedies, undecided rows, no-key lines, §1a note, parser
  rows, M3 rows, M10a dispute row). `jf2_7` no longer counts the
  seat-check step (now carrying `--seeds`) as a verify run.

## Judgment calls (errata E57 "R7-2")

1. Undecided `export` seats: report lines omit ", sc:…" and say once "no
   seat check printed: seats @j and @k are undecided, and a seat check
   covers every seat's key" (spec gives only the no-key form).
2. `verify` of a partly keyed card alone keeps "seat @i (keyed by the
   card)" without a value; with keys/seeds the keyed lines print after
   seating.
3. Mismatch refusal's "run's other seats' keys": card xpub, rule-seated
   plate, else a given seed of the seat's fingerprint or letter; several
   missing: "the plates or seeds of seats @j and @k".
4. The drop line and the no-seat-check line are notes on stderr (no
   "warning:" prefix).
5. Keep-apart note only when a seat check was printed.
6. "checks nothing: seat @j" names the first keyless seat.
7. `render::bip388_policy` (no set id) yields empty seat checks;
   `bip388_policy_in` takes the set id. An md1 sibling and the M10a corpus
   use an all-zero set id.

## Spec-thread items

1. The fingerprint-only line's plural (spec gives the singular tail only).
2. The undecided seats' "no seat check printed" form.
3. The fingerprint-less plate's text in `member`/`address`/`create` (the
   spec gives `verify`'s).

## Not done

- No new CLI command for migration: the spec's migration is the former-form
  refusal naming a re-print by `create`/`upgrade`, which is built; no other
  print was specified.
- No whole-diff review dispatched (out of this brief).
