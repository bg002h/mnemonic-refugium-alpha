Verdict: 0 Critical, 1 Important, 9 Minor, 3 Nit

# R0 r3: `design/IMPLEMENTATION_PLAN_mr_v0_1.md` + `design/TRACE_mr_v0_1.md`

Reviewer: R0 r3 adversarial reviewer (subagent), 2026-09-28.

**Inputs:**
- the plan and TRACE at `68faa0e` (branch `claude/project-thread-o0042a`);
- the r2 report;
- the spec, `git show 764aba8:design/SPEC_refugium_mr1.md` (6,280 lines);
- descriptor-mnemonic `18b4a76` (md-codec 0.48.3, md-cli 0.20.3);
- ms-codec 0.10.0 at `mnemonic-secret` `8fef227`;
- ms-codec 0.9.0, downloaded from static.crates.io.

**Method:**
- I parsed TRACE with the table's `\|` escapes handled. It has 1,013 data rows, and every row has 10 fields.
- I read **every** re-tagged row against the spec text, not a sample:
  - M10a: 161 rows;
  - M10b: 44 rows;
  - M13b: 80 rows;
  - M13a: 150 rows, all 51 flag rows and all 99 non-flag rows.
- I checked the D9 claim against md-cli's `main.rs` and `cmd/repair.rs`.
- I diffed ms-codec 0.9.0's crates.io source against the 0.10.0 source.

## 1. r2 folds: is each finding resolved?

| r2 | Resolved? | Note |
|---|---|---|
| I1 Liana key via `derive_address` | **Mostly** | §1 now has the carve-out. D11 makes `render_member` the only route for every verb. M3 has two new rows (`m3_render_liana_c_ge2`, `m3_render_liana_leaf_removed`). The per-verb rows r2 asked for (M11 `address`, `member --as descriptor`/`--for-spend`; M12 export objects; M14 Core `deriveaddresses` on a `-tr` member with c ≥ 2) were not added (m3 below). |
| I2 M10 split forward deps; TRACE untagged | **Partly** | TRACE is re-tagged with distinct prefixes, and the counts are right (M10a 161, M10b 44, M13a 150, M13b 80). The hot-seat test and BIP-85 moved to M10a. The mechanical rule still leaves forward dependencies (**I1** below). |
| m1 repeated `@j` | Partly | D4's lexer refuses it. There is no TRACE row for it, and D4 does not say that it certifies shape only (m6). |
| m2 Liana text; lexer phase | Yes | D4 computes the xpub, and M3 builds the lexer. |
| m3 generator phase | Yes | M1. |
| m4 TRACE forward refs | **Not folded** | This finding is absent from the §8 map (m4). |
| m5 Kind labels | Deferred, with a reason | Acceptable while TRACE is re-anchored before M1 (§6 step 2). The D-labelled verb refusals are still there (for example `m10a_seat_duplicate_keys_refused`, `m10a_seat_candidates_refused_text`). |
| m6 P0 rationale | Yes | §1 cites Cargo semver. |
| m7 ms-codec | Yes, bar one item | crates.io 0.9 is verified (§4 below), and `all-languages` is named. The language-byte → `bip39::Language` mapping is still not pinned (m9). |
| m8 exit codes | **Yes** | See §3 below. |
| m9 spec file on branch | **No** | The fold says "this branch carries only the plan". That is false (m8). |
| m10 Pr value | Yes | D13, `PROVISIONAL_PR = 499`, with an M1 check against the SLIP-0043 list. It is consistent with spec L1428/L2479 ("Pr below 512"). |
| m11 D12 claim | Yes | Softened. |
| Nits | Partly | n1 is effectively resolved: D10 names "whitespace and `-`", which is md-codec's `codex32.rs` rule. n2, n3 and n4 are not folded, although §8 says the nits were folded (m5, m7). |

## 2. The mechanical re-tag

## Important

### I1. The re-tag leaves M10a and M13a rows whose prerequisites sit in the later half

**(a) The hot-child index search is in M10b, but M10a rows need it.**
- TRACE puts the base search rule in M10b:
  - L3409 `m10b_hotchild_search_first_free`: first i in 0…15 whose child letter is free;
  - L3841 `m10b_hot_vec_parent_own_letter`: the parent's own letter is not free, so i = 1.
- These M10a rows cannot pass without that search:
  - L3412 `m10a_hotchild_exhausted_refused`. This is the search's own exhaustion refusal, "no free letter among seed <L>'s children of this length".
  - L3816 `m10a_hot_vec_r20i1_index_search`. This vector *is* the search: i = 0 when child 24/0's letter K is free, and i = 1 when 24/0's letter B is taken by a cold seat.
  - The M10a vectors run as `create … --hot-child A:24`, and the search picks their i:
    - L2836 `m10a_kit_vec_r21i3_hot_kit`;
    - L3879 `m10a_hot_vec_no_cold_owner_key`;
    - L2899 `m10a_c1_vec_creator_ABH`.
- The spec separates the two parts. L3409-3415 says "That base rule is the owner's; the **floor** restricts its candidates … (*default*, … pending the owner)". The base search is the r21 owner ruling. Only its refinements (the parent-letter exclusion and the floor) are the Q25 note.
- As tagged, an M10a implementer either builds the M10b search early, with its rows uncounted, or cannot bring the M10a rows GREEN. This is the same class of problem as r2 I2.

**(b) `m13a_upgrade_create_parity` (L4826, §7 upgrade) is in M13a.**
- The row's content is "`upgrade` … work[s] exactly as in `create`, except that `upgrade` admits two existing seeds that share a letter".
- It cannot be tested before the `upgrade` verb exists, and that verb is M13b.
- The rule was keyed on the Rule column, and this row's Rule column says "create parity".

**Fix:**
- Move L3409 and L3841 to M10a (`m10a_hotchild_search_first_free`, `m10a_hot_vec_parent_own_letter`).
- Keep L3409's Q25-note gate only on its "free" refinements. Alternatively, split the row into the owner's base search (ungated, M10a) and the parent-letter / reservation refinement (Q25 note).
- M10b then holds exactly the floor, history, retire, compromised and cross-card rows, which is what the plan's M10 text says it holds.
- Move L4826 to M13b as `m13b_upgrade_create_parity`.
- Recount: M10a 163, M10b 42, M13a 149, M13b 81.

## Minor

- **m1. M13b holds four `create` rows. The same kind of row elsewhere stays in M13a.**
  - These four went to M13b because their text says "create/upgrade":
    - L947 `m13b_create_print_reserved_child_advice`;
    - L2285 `m13b_create_tr_internal_key_notice`;
    - L4238 `m13b_create_print_earliest_epoch`;
    - L5052 `m13b_create_echo_rows_units`.
  - These six "`create` and `upgrade`" rows stayed in M13a: L1669, L1727, L1874, L2446, L2580, L4660.
  - As tagged, M13a ships a `create` that omits the earliest-epoch print, the internal-key notice and the row echo.
  - This is not a forward dependency, since M13b follows M13a, but `create` is incomplete at M13a's close.
  - **Fix:** move the four rows to M13a (`m13a_create_*`), and state the rule as "rows only `upgrade` has → M13b".
- **m2. `--hot-on` is split between phases, and the plan says otherwise.**
  - The plan's M10 text lists `--hot-on` under M10b.
  - TRACE puts `--hot-on` rows in M10a:
    - L3333 card given plus the hot-seat test;
    - L3389, L3393, L3395, L3396, the r22 M6 refusals;
    - L3339, the device line.
  - It puts the floor half in M10b: L3346, 3347, 3364, 3368, 3371, 3387.
  - The split is workable, because the M10a half needs no floor.
  - **Fix:** say "the floor and history half of `--hot-on`" in the M10b text.
- **m3. There are no verb-level Liana rows (r2 I1, second half).**
  - D11 forbids `derive_address` and `to_miniscript_descriptor*` for a `tr` member.
  - The only tests are M3's on `render_member` itself.
  - An M11 `address`, `member --as descriptor|policy`, `--for-spend`, or an M12 `importdescriptors`/`scantxoutset` object built by a direct md-codec call would pass every traced row and emit a well-formed, wrong address.
  - **Fix:** add one golden row per verb for `owner-heir-tr` at (e, s) with c ≥ 2, and one for a leaf-removing row: `m11_address_liana_c_ge2`, `m11_member_descriptor_liana_c_ge2`, `m12_export_liana_c_ge2`. Also add an M14 Core `deriveaddresses` cross-check on a `-tr` member with c ≥ 2.
- **m4. r2 m4 is unfolded and absent from the §8 map.**
  - Plan M6 still lists as M6 RED "the F-217 decode vector (… prints the (0,0) md1 with a warning)". TRACE has it only as `m11_decode_vec_f217`, so the M6 row count will not include it.
  - `m4_hdr_vec_card_string_set` (L1604, "one valid single-string `mr1` card") needs the payload (M6).
  - `m2_str_vec_valid16`'s "payload layer refuses it" half needs M4/M6.
  - **Fix:** split each into a codec half and a later half, or retag it.
- **m5. The "Needs" column is stale for the new rows (r2 n2 and n4 unfolded).**
  - `m9_guard_unengraved_text` (M9) prints the set id and card digest, and `m10a_kitnote_digest` (L1672) records the digest. Both need M7, but M9 lists "M3, M6" and M10a lists "M6, M9".
  - M14 and M15 still "Need M13".
  - M11's "M2-M10" is ambiguous now that M10 is split. M11 and M12 need only M10a (their three Q25-note rows are about child entries, not floors). M13a's floor, history, `--retire-child`, `--first-hot-child` and `--compromised` rows need M10b.
  - **Fix:** spell out a and b in each entry. "M11: M2-M10a; M13a: M11, M10b" also lets M11 start before M10b.
- **m6. The repeated-`@j` refusal is untraced (r2 m1).**
  - D4 adds the refusal, but no TRACE row pins it. It should be in M3, for example `m3_lexer_repeated_at_j_refused`, with the typed-numbering text.
  - D4 still does not say that it certifies shape only.
  - `create` therefore depends on the M6 and M9 checks run on its own mint, since rust-miniscript accepted mixed `after()` kinds in r2's probe. Say so in D4 or in M13a.
- **m7. The counts and "How to read" text are stale after the fold.**
  - The plan and the TRACE header say 1,011 rows. There are 1,013, because the two `m3_render_liana_*` rows were added.
  - The counts table's M3 row does not include those two rows.
  - The closing paragraph still says "the plan should consider splitting" (r2 n3).
  - "How to read" still gives the prefix as `m<N>_` and the phases as M10/M13.
  - It still names `m13_create_removed_flags_rejected` (now `m13a_…`).
  - The phase gate quotes these counts, so they must be right.
- **m8. The r2 m9 fold is not true.**
  - §8 says "this branch carries only the plan".
  - On this branch, `design/SPEC_refugium_mr1.md` is still the 702-line round-2 draft, and `764aba8` is not an ancestor of HEAD.
  - That file sits at the exact path the plan header calls normative.
  - §6 step 2 re-anchors TRACE before M1, but nothing stops a worktree reader from opening the stale file.
  - **Fix:** delete it, or give it a one-line banner pointing at PR #1, or rebase.
- **m9. D8(a)'s Mnem default still has no pinned mapping from the language byte to `bip39::Language`.**
  - That mapping is port-visible.
  - Pin it from ms-codec's own table, or note that the rows stay unshipped under Q20 until the spec thread rules.

## Nit

- **n1.** D9 should say that "usage error" includes bad argument values found after parsing: md-cli's `CliError::BadArg`, 56 sites, including unreadable `--in` files. Otherwise a port may map those to 1.
- **n2.** Two problems with the new M3 rows:
  - They are labelled §5, but their first quote is at L1818-1819 (§4).
  - Their second quote, "the template as written", occurs at L2155, L2321 and L2440. Name L2321 at re-anchor.
- **n3.** §5's Q25 row "Gates M13 re-validation" should read "M10b and M13a".

## 3. D9 against md-cli

**Verified.** In md-cli `main.rs:891-905`:
- clap parse errors exit 2 (clap's default);
- `Err(CliError::BadArg)` exits 2;
- every other `Err` exits 1;
- `Ok(code)` passes through.

`cmd/repair.rs` returns `Ok(2)` when a string cannot be corrected, `Ok(5)` when strings were corrected, and 0 when they were clean.

D9's "0 success, 1 refusal or error, 2 usage error", with `repair` at 0/5/2, matches (n1 aside).

## 4. D8: ms-codec 0.9.0 against 0.10.0

**Verified.**
- crates.io lists 0.9.0 (2026-09-06, not yanked) as the newest version, so 0.10.0 is unpublished and the registry pin must be 0.9.
- `diff -rq` of the 0.9.0 crate's `src/` against the local 0.10.0 `src/` differs **only in `hashlock.rs`**. This agrees with the CHANGELOG: 0.10.0 changes the `qr_text` signature, renames `digest` → `digest_sha256`, and adds `HashKind`.
- `decode.rs`, `inspect.rs`, `payload.rs`, `tag.rs`, `consts.rs`, `envelope.rs`, `shares.rs` and `error.rs` are byte-identical. So is every `Payload`/`Tag`/`InspectKind` variant; the 0.9.0 CHANGELOG says "No behaviour change to any existing verb".
- 0.9.0 has MSRV 1.85 and edition 2021, which is compatible with M1's toolchain.
- Its runtime dependencies are getrandom, pbkdf2, sha2 and zeroize. bip39 is dev-only, so D8's `all-languages` feature goes on mr's own bip39 dependency, as the plan says.

## 5. Internal consistency and forward dependencies

- The phase table, the phase text and the fold maps agree, except for:
  - the M10b `--hot-on` wording (m2);
  - the M6 F-217 vector (m4);
  - the Needs entries (m5);
  - the stale counts (m7).
- The counts in §3 match TRACE's tags: M10a 161, M10b 44.
- The only new forward dependencies are I1's three groups:
  - the search rows in M10a;
  - the M10a vectors that run the search;
  - `m13a_upgrade_create_parity`.
- The M13a rows gated on the Q25 note need M10b. That is satisfied if M13a's Needs names M10b (m5).
- D4, D11 and M3 are consistent:
  - M3 builds both the lexer and `render_member`;
  - `liana_unspendable_xpub(leaf_pubkeys, network)` is public at `nums.rs:50`, and the network sets only the version bytes;
  - `descriptor_from_text` is at `descriptor_route.rs:117` and `chunk::split` is at `chunk.rs:241`, as §1 says.
- D13's value, 499, is consistent with spec L1428/L2479.
