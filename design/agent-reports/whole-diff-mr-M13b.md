# Whole-diff review: M13b (`mr upgrade`)

- **Scope:** `git diff 23b6c35..d1f82bd` (branch `claude/project-thread-o0042a`), plus the toolkit manual commit `14c950a` (`docs/manual/src/40-cli-reference/45-mr.md`).
- **Normative sources:** spec §7 `upgrade` (L8536-L8631), §4 seating rule (L4076-L4110), §5c (rerun L5325, r21 I3 upgrade vector L5519, r32 I-1 vector L5427, r24 M1 vector L6764), §6 (L7451-L7460), §7a; errata E47 (the allowlist) and E48; plan §3 M13 and the R0 items m2, m6; TRACE (92 M13b rows).
- **Reviewer:** independent adversarial whole-diff review, 2026-09-30.
- **Method:** I read the diff and ran throwaway probe tests (`crates/mr-cli/tests/zz_probe_m13b.rs`, now deleted) through the `m13b_common` helpers. Each finding below cites its probe.

## Verdict: RED

There are two Important findings, and both give wrong seating or path information on a card that `upgrade` issues.

- **I-1:** the §4 seating-rule check skips the hot seat.
- **I-2:** the kit notes print convention origin paths for a card whose paths are explicit.

Nothing Critical was found. The (0, 0) proof, the witness forms, the round trip and the secret-output guarantees all hold.

## Critical

None.

## Important

### I-1: `upgrade` leaves the hot seat out of §4's rule check, so it issues a card that the heir's rule seats differently from the funded wallet

- **Where:**
  - `crates/mr-cli/src/create/uprun.rs:139`: `let ruled: Vec<u8> = (0..n).filter(|&i| !up.keyed(i) && Some(i) != hot)`. The `check_bindings` call at L167-L174 then covers only the non-hot seats.
  - `crates/mr-cli/src/create.rs:1309-1334`: the hot child's key is checked against the md1 (`hot_seat_check`) and against `--keys`. It is never put through the rule.

**What the spec requires (§4, L4076-L4080).** "`create` and `upgrade` apply the heir's rule to the explicit bindings and **refuse** when the rule would seat any key differently: then an heir would seat it wrong and scan scripts that never held funds."

- The heir's rule has no precedence that fills the hot seat from plates. The hot child's extra plate (§5c: "one extra mk1 plate per seat, the hot seat included") goes through steps (2) and (3) with the others.
- In `create` the gap cannot arise, because every seat has its own convention path.
- In `upgrade` two seats may share an origin path (§4 L4102: it only warns). On a card without a Fingerprints TLV, canonical order (3) decides. Leaving the hot key out of the group changes what (3) gives the other seats.

**Probe.**

- Setup:
  - md1 `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))`, both seats at `m/48'/1'/0'/2'` (`Paths::Shared`), no Fingerprints TLV, keyless, with a `--witness-descriptor`.
  - Seat @0 is hot child 24/i of a parent A (`SeedSpec::tag(0,"zzp0")`); @1 is `SeedSpec::tag(1,"zzq0")`.
  - Flags: `--hot @0 --hot-child A:24 --first-hot-child A --no-fingerprints --accept-typed-letter @1`.
- `upgrade` exits 0 and issues the card.
- `mr verify <card> --keys <hot child's plate> <@1's plate>` prints `plate 1 → seat @1` and `plate 2 → seat @0`, then `verify: passed`. That is the swapped seating, and it passes silently.
- This happened for 7 of the 10 parent seeds tried (tags `zzp0`…`zzp9`).
- **Control:** the same keys with the same child key given as a plain `--keys @0=<record>` (no `--hot`) are refused: "the heir's seating rule seats record 2 at @0, not record 1: an heir would seat it wrong and scan scripts that never held funds".
- `member --for-spend` and `export` do not trust canonical order ("seats @0, @1 are undecided …"). But `verify --keys`, `member` and `address` seat by the rule and use the swapped seating.
- The funds are not lost: `export --try-seatings` finds them. But the card breaks the invariant the refusal exists for, and the minting check (`verify --keys`) confirms a wrong seating.

**Fix.** After the hot child's xpub is derived (create.rs ~L1315), run `plates::check_bindings` over every seat the md1 does not key, the hot seat included. Give it the child's key as a record at the seat's path with the child's master fingerprint. Refuse as for any other key (`RuleSeatsDifferently`). Add a TRACE row, for example `m13b_upgrade_hot_seat_in_rule`, with this probe's input, and a line in E48 (14).

### I-2: in every kit, the origin-path note prints the path convention's path for an upgraded card with explicit paths

- **Where:** `crates/mr-codec/src/kits.rs:1510-1517`: `convention_path(i, seat.round, card.network)` is printed for every card. `create.rs:1614` sets `ks.round` (0 for a non-convention md1) and never passes the card's resolved paths.

**Probe.**

- Run the default `Up::new(OH)` `upgrade` (BIP 48 accounts `m/48'/1'/0'/2'`, `m/48'/1'/1'/2'`; the card's `path_convention` is clear).
- Kit alice's notes read "seat @0 (letter A): origin path m/499'/1'/0'" and "seat @1 (letter B): origin path m/499'/1'/1'".
- The same run's role table and extra-plate commands give `m/48'/1'/0'/2'` and `m/48'/1'/1'/2'`, which is correct.
- The line exists because "a seat held only as an ms1 plate has its path on no plate, and no stock tool reads the card" (§7, stress-2 RECOVERY M6). An heir who derives at the printed path with a stock tool gets another key and finds nothing.
- Spec §7 `create` words the line for the convention ("rebuilt under the path convention"). `upgrade` "works exactly as in `create`", but for a card whose paths are explicit only the resolved path is true.

**Fix.**

- Give `KitSeat` (or `KitCard`) each stored seat's resolved origin path. Print it, and print the convention form only when the card sets the flag.
- Add an E48 reading, since the spec text is create's.
- Add a TRACE row asserting the note on a BIP 48 upgrade.

## Minor

### m-1: E48 (1) and the manual say the witness parse comes before any line; for `--witness-descriptor` it does not

- **Where:**
  - `uprun.rs:83-84` stores the raw text.
  - `crates/mr-codec/src/upgrade.rs:454-460` parses it only inside `check_witness`, from `proof`. That is after `run_numbered` has pushed stdout lines, and `main.rs:231` writes the report on failure too.
- **Probe:** `--witness-descriptor 'wsh(garbage)'` prints on stdout "md1 card, in the stored numbering: …" and "tip = 1,000,000, …", then `mr: \`--witness-descriptor\` is not a witness \`upgrade\` can read (not echoed) …` (exit 1).
- The output is not a leak (the value is never quoted), but the stated order is false. The manual repeats the claim ("every refusal of the md1 and its witness comes before any line").
- **Fix:** parse (and `into_single_descriptors`) in `uprun::read` and store the parsed descriptor. Otherwise, correct E48 (1) and the manual.

### m-2: the md1 is set aside as its own sibling only when the decoded payload is identical and the flag is `--sibling`

- **Where:** `crates/mr-cli/src/create.rs:1096-1107`.
- **Probes:**
  - A keyed copy of the keyless md1 being upgraded, given as `--sibling`, is refused: "this card's seat @0 collides with md1 89296a23's seat @0 (the same xpub): one key on two cards; `upgrade` keeps the md1's keys, so the fix is `create` on a new account".
  - The md1 itself (keyed) as `--bundle-card` is refused the same way.
- Both are the wallet being upgraded (§7: "The md1 being upgraded is not its own sibling"), and the advice sends the user to a new account for no reason.
- **Fix:** set aside any given md1 whose template id and resolved paths are the upgraded md1's, and whose Pubkeys TLV agrees with the seats' keys. Name `--bundle-card` in the rule, or refuse it with a pointed text.

### m-3: E48 (8) misnames what `upgrade` skips

- E48 (8) reads "No mint check (`create`'s minimum-deposit check)".
- The check skipped at `create.rs:1564-1567` is `card::mint_check` (`crates/mr-codec/src/card.rs:778`): md-codec's **admitting** encoder must admit the payload, and its bytes must equal the unadmitted ones.
- The minimum-deposit print is dropped separately (`policy.rs` `deposit: false`).
- **Fix:** restate E48 (8) as two readings. (a) No admitting-encoder mint check: P is the md1's unadmitted re-serialisation (§7), and an older md1 may predate md-codec's mint policy. (b) No minimum-deposit print.

### m-4: under `--min-lead 0`, a height deadline equal to the tip gets no sweep message, though its path is spendable in the next block

- **Where:** `crates/mr-codec/src/upgrade.rs:554-559` (`v < now` is "past", `v - now < need` is "soon"; with `need = 0`, `v == now` is neither).
- **Probe:** `after(1000000)` at tip height 1,000,000 with `--min-lead 0` prints "  deadline: height 1,000,000 (≈ 2030-03-17)" and no sweep message.
- Consensus disagrees:
  - Core's `IsFinalTx` treats `nLockTime` < the including block's height as final, and the next block is 1,000,001. BIP 65 needs `nLockTime ≥ 1,000,000`, so the heir path spends in the next block.
  - `mr member --for-spend` itself prints "final at the next block once the tip's height is at least it".
- The TRACE row `m13b_upgrade_sweep_trigger_text` pins the spec's "before the tip". This is a spec-thread question: add it to E48 (10), or fire at `v <= now` for height locks.

### m-5: plan R0 items m2 and m6 are not honoured

- **Plan m2** (`IMPLEMENTATION_PLAN_mr_v0_1.md:1938`) says: "M13b asserts `upgrade` produces a byte-identical card" for the keyed test cards of M10a-M12. No M13b test does this. `m13b_upgrade_create_parity` compares against `create` only.
- **Plan m6** (L1942) says: "M13b asserts each shared closing print (keep old extra plates, per-seed rehearsal line, keyed and non-English lines) explicitly, not only via parity".
- `grep -n 'if this set replaces another\|for seed .: run\|signet\|BIP-39 phrase' crates/mr-cli/tests/m13b_*.rs` finds none of these prints. My probe shows `upgrade` does print the first two.
- **Fix:** add the assertions, or record the waiver in TRACE's M13b notes.

### m-6: the "exact sweep" leaves out values `upgrade` already has

- **Where:** `uprun.rs:337-347`.
- The three commands carry the placeholders `<mr1>`, `H` and `T`, though the run holds the minted card and the tip. §6 says it "prints the exact sweep".
- Step (3) also omits §7a's `--as policy|descriptor`.
- On a fully keyed card `--keys <mk1…>` is not needed.
- **Fix:** print the card strings and the given `--height`/`--time`, and keep `E`/`I` as placeholders. Or record the reading in E48 (10).

## Nit

- **n-1 (FOLLOWUPS status format).**
  - `mr-m13-card-capacity` reads "`resolved` at the M13b phase close" with no SHA; the convention is `resolved <COMMIT>`.
  - `mr-m11-m13-guard-flags` and `mr-m11-m13-seeds-kits-wiring` resolve their "M13 part", yet the M11, M12 and M13 parts are all now done. For example, `export`'s warn-only tip check is at `crates/mr-cli/src/export.rs:314`.
  - Mark each item `resolved <SHA>` as a whole, so neither reads as half-open.
  - Resolving the three is justified by the rows cited.
- **n-2 (r32 I-1 vector coverage).** `m13b_upgrade_vec_partial_keyed_extras` covers the `upgrade` legs and the fingerprinted card's `verify --seeds B,C` / `A′,B,C`. The `--no-fingerprints` twin, `export --seeds B,C`, `member`/`address`, `member --for-spend` and the signet twin are covered only on non-`upgrade` cards (`m11_verify.rs`, `m12_export_keyed.rs`, `m10a_seating.rs`). This is acceptable, but the TRACE row could say so.
- **n-3 (S6 has no RED commit).** Its tests pin behaviour that already exists: flag coverage turned live, `upgrade` cases in the every-verb guard, and the r10 label hint. They pass on first run because `upgrade` runs through `create`'s code. TRACE's phase table records this truthfully. Acceptable.

## The implementer's open questions

1. **E48 (3), a witness when any seat is unkeyed.** Agreed; this is the sound reading. §4's reason, "A keyless md1 has no addresses to compare", applies to every seat the Pubkeys TLV does not key: the md1's own addresses cannot be derived, so nothing proves those seats' seating. The owner should still confirm the wording.
2. **The two M10a rows now pass `--heir-holds-hot-path`.** Correct. Spec L5325 says "`upgrade` runs the same rerun and needs the same flag, epoch 0 included, where the test without `hot` passes". In both rows, at tip 1,280,000, bob's own branch `after(1300000)` does not spend at epoch 0 and the hot branch does, so the rerun fires. The new `rerun_fires` gives `create` the same result as before: `first_epochs` returns only the first receivable epoch there, and create's test without `hot` already refuses where it fires.
3. **The r24 M1 vector keys @0 and @1 from the md1's Pubkeys TLV.**
   - This departs from the spec vector's inputs: `--seeds A,C1 --keys @2=<C2 record>` implies the seeds fill @0 and @1.
   - The build, like `create`, takes an unkeyed seat's key only from `--keys`.
   - The refusal under test, a shared parent letter, does not depend on how @0 and @1 are keyed. The test is valid.
   - E48 (15) records the change; the spec thread should restate the vector.
4. **The three FOLLOWUPS marked resolved beyond the brief.** Each is justified by live rows. See n-1 on the status format.

## What held under attack

- **Round trip.**
  - An `upgrade` of the owner-heir md1 (BIP 48, keyless, with a descriptor witness) passes: `decode`, `verify --against <md1>`, and `verify --keys` with fingerprinted plates (seats in order).
  - `member --epoch 0 --slot 0 --for-spend --as descriptor` emits exactly the wallet's descriptor (checksum `#vl48p4nm`, equal to the md1 wallet's).
  - `export` scans member (0, 0) at the md1's keys and paths.
  - `m13b_upgrade_create_parity` shows `upgrade` of a convention md1 is byte-identical to `create`.
- **Witnesses.**
  - A swapped seating is refused with both seatings printed ("witnessed seating @0=record 2 @1=record 1; the rule's seating @0=record 1 @1=record 2").
  - An unreadable witness is named by its flag and never quoted.
  - Only `--funded-address` relaxes the stub refusal, as §2 says.
- **(0, 0) proof.** `check_00` compares the tree, template id, resolved paths and policy id. P-differs has three causes. The policy-id pair and the re-mint line appear when the TLV is added.
- **Secrets.**
  - Every new text quotes only public typed values or labels ("record 2").
  - `Md1Unreadable` drops md-codec's quoted parts.
  - The new files name no stream; the source scan walks `src/` recursively and passes.
  - The every-verb guard covers 21 `upgrade` routes.
- **Exit codes.** The md1 positional and `--witness-md1` are refused by the parser (exit 2, E47's reading for card-flag values). Every other refusal exits 1.
- **Manual.** `mr upgrade --help` matches the chapter's table. `make -C docs/manual lint` with `MR_BIN`, `MNEMONIC_BIN` and md/ms/mk from `/home/claude/lintbins/bin`: `[lint] OK`, `Summary: 0 error(s)` (only lychee skipped).
- **Formatting.** No CRLF in any changed file; `git diff --check` is clean in both repos.

## Gates

Each gate was captured once under `/home/claude/scratch-m13b-r1/` and grepped.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | 1,557 passed, 0 failed, 1 ignored (EXIT 0) |
| `cargo test --locked --doc` | 1 passed (EXIT 0) |
| `cargo fmt --check` | EXIT 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | EXIT 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | EXIT 0 |
| `bash ci/repro/vendor-freshness.sh` | OK (md-codec 6cf6599, miniscript ff4732e grounded) |
| TRACE M13b by exact name | 92 of 92 passed |
| TRACE M13a by exact name | 279 of 279 passed (287 names in TRACE; the 8 unmatched are retired `m13a_fold_r2…r7` rows) |
| TRACE M12 by exact name | 139 of 139 passed |
| TRACE M11 by exact name | 226 of 226 passed (227 names; `m11_member_forspend_network_warn` is retired) |
| Manual lint (MR_BIN set) | `[lint] OK` |

The probe file was deleted, and the tree is clean apart from this report.
