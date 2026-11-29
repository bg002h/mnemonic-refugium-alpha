Verdict: 0 Critical, 0 Important, 3 Minor, 4 Nit

# Whole-diff review: mr M2 (mr1 string layer)

- Scope: `git diff claude/project-thread-o0042a..m2-string` in `/home/claude/wt/mr-m2` (3 commits: 531a1c0 RED, 16baa56 GREEN, 4df7973 corpus). 27 files, +2070/-5.
- Measured against: plan D3, D9, D10, the M2 section and §4; the 15 M2 TRACE rows; spec §3 "String layer and checksum" at `mnemonic-refugium` a3897e5 (L1816-L1884).
- External sources: bip-0093 and bip-0173, fetched from `bitcoin/bips` master today. The md-codec pin is `be1058f` (`bch_decode.rs`, `codex32.rs`, `chunk.rs`) and md-cli is read at the same commit.

## Gates (run in the worktree)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0. 11 binaries, every one ok; m2_string 15/15, adversarial 9, sweep 3 (+1 ignored), indel 4, mixed-case 8 |
| ignored `m2_port_bch_sweep_full_two_error` (4.1M decodes) | ok, 39.4 s |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | 0 |
| `cargo fmt --all -- --check` | 0 |
| `RUSTDOCFLAGS=-D warnings cargo doc --locked --workspace --no-deps` | 0 |
| `ci/repro/vendor-freshness.sh` | OK. md-codec 433 files and miniscript 98 files grounded |
| The 15 `m2_*` test names in `m2_string.rs` against the 15 `\| M2 \|` TRACE rows | exact set match |

The `target/` directory I created has been deleted. A throwaway probe test (`tests/zz_review_probe.rs`) was added, run once and deleted. The worktree is clean apart from this report.

## Independent verification of the external facts

I wrote a Python re-implementation using only BIP 93's `ms32_polymod` (GEN and init as given in the BIP) and BIP 173's `bech32_hrp_expand`:

- `MR_REGULAR_CONST` = top 65 bits of SHA-256("shibbolethnumsrefugium") = `0x085d21404aee15059`. md1's value `0x0815c07747a3392e7` and mk1's `0x1062435f91072fa5c` come out of the same computation.
- All four pinned vectors reproduce byte for byte: `mr1qqqqqqqqqqqqqqqq5saqe93dj7z0t` (valid), `…5e7s2tj8lmj64` (md residue over "mr"), `…99yhr8stwnm8h` (md residue over "md"), and md's check string `md1yqpqqxqq8xtwhw4xwn4qh`. The POS2 string fails to verify.
- Positions: md-codec's `decode_regular_errors` returns indices into `data_with_checksum`, using `k = L-1-d` (see its module doc and `chien_search`). mr passes it exactly the symbols after `mr1` with separators stripped, so no offset is needed. The spec's "0-indexed from the first symbol after `mr1`" holds, and both of these confirm it:
  - the exhaustive single-error sweep at L = 93 (all 93×31 cells go through `repair::repair` and assert `position == pos`);
  - `m2_repair_vec_pos2` (position 2, `p`→`q`, exit 5, and the same for grouped upper-case input).

## The implementer's notes

**(a) md T2e/T2f/T2g (count mismatch, index gap, chunk-set-id mismatch) deferred to M8. Deferral accepted, but it is not recorded anywhere.**
- These cells need the Q11 chunk-header layout, which does not exist yet, so deferring them is correct.
- The only record of the deferral is a doc comment in `m2_bch_adversarial.rs`. Plan M8 ("Split and reassemble, atomic repair across chunks…") has no matching TRACE row. The closest are `m8_chunk_repair_atomic`, `m8_chunk_header_layout` and `m8_chunk_split_reassemble`, and none of them names header-mismatch refusals.
- See Minor-2.

**(b) Defaults. All four are accepted.**
- The error wording is marked *default* in `error.rs` and pinned in the corpus JSON for the Go port.
- Corrected output has separators removed and keeps the input's case. This matches md-cli, which also emits unbroken strings, and md-cli's M-9 input-case rule.
- The "mr1 string i" report line is md-cli's `emit_text` format character for character, with `md1 chunk` replaced by `mr1 string`.
- The corpus layout is flat `<name>.card.txt` + `<name>.json` + `manifest.json`. The drift gate (`m1_cli::corpus_drift_gate`) regenerates it and compares both the file set and each file's contents, and it passes.
- One small wrinkle is in Nit-1.

**(c) The md-residue vectors refused as `Uncorrectable` by `repair`. Accepted.**
- The spec says only that these strings are "refused". It does not say what `repair` must do with them.
- Both strings differ from VALID16 in 12 of the 13 checksum symbols. The decoder is deterministic and finds no codeword within weight 4, so `Uncorrectable` is a fixed, reproducible outcome, and it is right to pin it in the corpus.
- A port that "repaired" either string into some other mr1 word would fail the vector, which is the behaviour we want.

**(d) BIP 93 counts the expanded HRP inside the 93-symbol period; md1 and the spec count 93 symbols after the prefix. Correction and detection are sound, and the >93 refusal matches the spec. There is an undocumented divergence from BIP 93 (Minor-1).**
- What current BIP 93 says:
  - "Checksum selection depends on the expanded codeword length: the BIP-0173 expansion of the human-readable part followed by the complete data part … The regular checksum MUST be used when this length is at most 93".
  - `ms32_verify_regular_checksum` returns False when `MS32_HRP_EXPANDED_LENGTH + len(data) > 93`.
  - For a two-character HRP (5 expanded values), that caps the regular data part at 88 symbols.
- mr, following the spec ("data part … over 93 symbols") and md1, accepts up to 93 symbols after `mr1`.
- Why this is still sound:
  - The HRP is never a correction target. `parse` requires the literal `mr1` and refuses anything else with `WrongPrefix`, before any BCH work.
  - Errors can therefore only occur at polynomial degrees 0..L-1, and L ≤ 93 = ord(β).
  - At those degrees the β^d are distinct, so the BCH bound from the 8 consecutive roots β^77..β^84 gives distance ≥ 9 over the data positions. t = 4 correction and 8-error detection hold.
  - The HRP symbols (degrees L..L+4, which alias low degrees mod 93 once L > 88) contribute a fixed constant. It cancels in the residue and never carries an error.
  - The exhaustive L = 93 single-error sweep and the full two-error sweep (4.1M cells, which I ran) confirm this empirically.
- A related fact: BIP 93's init `0x23181b3` is exactly the polymod state after feeding `hrp_expand("ms")` from 1. I verified that `pm(he("ms"), init=1) == 0x23181b3`. So mr, like md1 and mk1, effectively feeds a 10-symbol constant prefix ("ms" then "mr"). This is harmless, and the spec pins it verbatim.
- The >93 refusal happens in `parse`, before any polymod. It is applied on both the verify path and the repair path, which matches spec L1854-L1856 exactly. md-codec keeps its own `>93` floor in `decode_regular_errors` as well.

**(e) Claimed latent md-cli bug: `apply_corrections` adds the position to the 3-character prefix length, so grouped input would be corrected at the wrong character. The bug as reachable is refuted; the latent precondition is confirmed.**
- `crates/md-cli/src/cmd/repair.rs:235` computes `abs_idx = 3 + pos` over the chars of `original`. That is only correct when `original` contains no separators.
- `original` always comes from `crate::cmd::read_md1_inputs`, and every input path strips separators first:
  - positional arguments: `read_md1_strings` → `strip_display_separators(a)`, `cmd/mod.rs:135`;
  - stdin `-`: `cmd/mod.rs:127`;
  - `--in FILE`: `cmd/mod.rs:65`.
- `strip_display_separators` (`md-codec/src/encode.rs:321`) removes whitespace, `-` and `,` everywhere, including inside the prefix.
- `build_reports` has two callers, lines 108 and 198, and both receive these stripped strings.
- So the wrong-character correction cannot be reached through md-cli today. It is a latent, undocumented precondition (the function should assert or document that its input is stripped), not a live bug. mr's `repair` does not have this problem, because it re-renders from symbols instead of patching the input text.

## Hostile input and edge-case probes (throwaway test, now deleted)

No panics in any case below.

| Input | Result |
|---|---|
| `""`, `" "`, `"---"`, `"\n\t"`, fullwidth `ｍr1qq` | `WrongPrefix` |
| `"mr1"`, `"MR1"` | `TooFewSymbols(0)` |
| `mr1ÉÉÉ` | `InvalidCharacter('É')` |
| `MR1QB` | `InvalidCharacter('b')` (reported in lower case, Nit-1) |
| U+200B (zero-width space) | `InvalidCharacter` |
| `mr1` + 1,000,000 × `q` | `TooManySymbols(1000000)` on both unwrap and repair, with no quadratic work |
| `m r-1…`, `-mr1…`, `  mr1…-  `, trailing NBSP or U+3000 | accepted (stripped). This matches md-cli's CLI behaviour; see Minor-3 |
| `mr1…,` | `InvalidCharacter(',')`, where md-cli would strip the comma (Minor-3) |
| 4 errors at positions {0, 45, 80, 92} on a full 93-symbol word | corrected, positions `[0, 45, 80, 92]` (the first and last symbols included) |
| Upper-case input with 1 error | output all upper case, never mixed |
| The t2i set and both indel cases | `Err(InString{index, Uncorrectable})`, deterministically |

**Atomicity:** `repair` returns `Result<Repair, Error>`, and `?` short-circuits on the first failing string. No partial `Repair` can be built, so atomicity holds by construction. `m2_repair_prechecks_refused` also pins it deterministically: one good, one corrected and one mixed-case string give `(2, MixedCase)`.

**Case handling:** mixed case is judged per string after separators are stripped, before the prefix and alphabet checks, on both the verify and the repair path. A mixed-case string that also carries a symbol error is refused rather than corrected (`m2_port_mixed_case_repair_rejects_mixed_with_symbol_error`).

**Vacuity check of the tests:**
- The generator and polymod are checked against a transcription of the BIP 93 Python, not against md-codec alone.
- The residue drift test recomputes all three residues independently of `residue_from_domain`.
- Every single substitution is shown to break verification for 6 lengths.
- The sweeps assert positions, not just success.
- The beyond-t tripwire is re-measured and still has 5× headroom.
- There are two weak branches (Nit-2), but the behaviour they exercise is correct.

## Findings

### Minor

**Minor-1: the divergence from current BIP 93's length accounting is undocumented in the code (a port hazard).**
- `bch.rs` and `codex32.rs` describe the code as "BIP 93's regular codex32 code, BCH(93,80,8)" and the init as "BIP 93's `ms32_polymod` init", with no caveat.
- A Go-port author reading bip-0093 today will find the expanded-length rule: HRP expansion plus data part ≤ 93, so ≤ 88 symbols after `mr1`. That author would refuse valid strings of 89-93 symbols, which carry 76-80 data symbols, and the port would not interoperate.
- The spec is explicit, so the implementation is correct. The fix is documentation only:
  - a paragraph in `bch.rs` stating that mr (like md1) counts the 93-symbol period over the data part alone, and why that is sound (the argument in (d): the HRP is never corrected);
  - noting that BIP 93's init already encodes "ms";
  - optionally a FOLLOWUPS entry so that the spec's §3 cites the BIP 93 revision.
- A test pinning a valid 89-93-symbol string as accepted already exists implicitly (`m2_str_regular_code_only` wraps every length 0..=80). Naming it as the BIP-93-divergence pin would help.

**Minor-2: the T2e/T2f/T2g deferral is recorded only in a test-file comment.**
- Plan M2 promises "ports of md-codec's `bch_adversarial`". Three of its cells were dropped to M8, and neither the plan's M8 section, a TRACE row nor FOLLOWUPS records them.
- Add an M8 bullet (or TRACE rows `m8_chunk_repair_count_mismatch`, `_index_gap`, `_set_id_mismatch`) so that M8's review can check they were ported.

**Minor-3: D10's "md1's rule" matches neither of md's two rules.**
- md-codec's codec layer (`codex32.rs:160`, `chunk.rs:525`) strips whitespace and `-` only *after* the `md1` prefix, so `m d1…` is refused.
- md-cli's input layer strips whitespace, `-` **and `,`** everywhere.
- mr strips whitespace and `-` everywhere and refuses `,`. That is harmless for integrity, because separators carry no symbols and the checksum covers every symbol.
- The cost is that a card copied from md-style comma-grouped output (md-codec's `render_grouped` takes an explicit separator) would be refused by mr while md-cli accepts it. Separators inside or before `mr1` are accepted silently.
- Fix: pick one rule, preferably md-cli's full set including `,`, since that is what `md repair` actually accepts. Then update D10's wording to say "anywhere, including inside the prefix" and add a test.

### Nit

**Nit-1: characters in reports are lower case even for upper-case input.**
- `Correction.was` and `now` are always lower case. For an upper-case (QR-form) input, the report says `'p' -> 'q'` while the corrected string it prints is upper case.
- Likewise `InvalidCharacter` reports `'b'` for a typed `'B'`.
- This is documented and matches md, but the spec asks for "its old … character", which was `P` in this case.
- Either echo the input's case or state the lower-case rule in the error and report docs as *default*.

**Nit-2: two ported tests have branches that assert nothing useful.**
- `m2_port_bch_adversarial_t2i_one_string_over_t_never_returns_original` and `m2_port_indel_set_fails_closed` each accept `Ok(r)` with `assert_ne!(r.strings, set)`.
- For the indel cases that assertion is tautological, since a string of a different length can never equal the original.
- Measured today, all three cases return `Err(InString{index, Uncorrectable})` deterministically. Assert that instead, so that a regression to a miscorrection is caught.

**Nit-3: two public functions have loose edges.**
- `codex32::render` silently masks symbols above 31 with `& 0x1f`. It is public, so a `debug_assert!`, or documenting it as crate-internal, would be safer.
- `bch::verify` is public and accepts words longer than 93 symbols. This is documented; `parse` is the guard.

**Nit-4: two small code and comment issues.**
- The guard `repair_one`'s `m == 0 || now > 0x1f` can never fire, because the magnitudes are GF(32) and md-codec already rejects zero.
- In `m2_str_regular_code_only`, the comment "96 (the long code's shortest)" is loose. Per BIP 93 the long code starts at an *expanded* length of 96, which for a 5-value HRP is 91 symbols after the prefix.

## Conclusion

- The M2 string layer is correct against spec §3, BIP 93 and BIP 173. I recomputed the residue and all four pinned vectors independently.
- Positions are 0-indexed after `mr1` and verified exhaustively at L = 93.
- The pre-checks (case, prefix, alphabet, the 93 bound) run before any BCH work, on both paths.
- Repair is atomic by construction and re-verifies the corrected word.
- No panics on hostile input.
- Every gate is green, including the ignored exhaustive sweep and vendor freshness.
- None of the findings blocks M2. Minor-1 and Minor-3 are worth fixing before the Go port reads this code; Minor-2 is bookkeeping.
