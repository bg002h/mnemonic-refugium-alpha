# REVIEW mr1 r38: adversarial review of the stress-2 minors fold (a95885b)

- **Scope:** `git diff 38d6fee a95885b` (`design/SPEC_refugium_mr1.md`, +352/−40) and its disposition table `design/agent-reports/FOLD-stress2-minors.md`. Each edit was checked against the whole spec, the owner rulings (status block, §9 Q15, Q17, Q25, Q37, stress-2 C1 and I1, E28 §1) and the source reports `/mnt/project-files/reviews/stress2/STRESS2-*.md`. Line numbers refer to the spec at a95885b.
- **Checked against source code, not only the spec:**
  - md-codec v0.48.3 at `/home/claude/descriptor-mnemonic`:
    - `header.rs`: `is_supported_version` = {4, 8}; 12 is reserved.
    - `varint.rs`: `write_varint` never writes the extension form below 15 payload bits, and never writes leading zeros.
    - `canonical_origin.rs`: `pkh` gives 44'; `sh(wpkh)` gives 49'.
    - `codex32.rs`: `wrap_payload` enforces at most 80 data symbols.
    - `chunk.rs`: `SINGLE_STRING_PAYLOAD_BIT_LIMIT` = 64·5 = 320; 37-bit chunk header; byte-sliced chunks.
    - `identity.rs`: `compute_md1_encoding_id` uses `encode_payload_for_identity`, which applies no admission.
    - md-cli `cmd/encode.rs`: a single string when the payload fits, chunks otherwise.
  - Upstream sources fetched live:
    - Krux `mnemonic_editor.py`: `calculate_checksum` recomputes the checksum word on a new mnemonic. `login.py`: the editor is skipped when `hide_mnemonic` is on.
    - BitBox02 `api/bip85.rs`: Lightning uses 19534'. `policies.rs`: `MAX_KEYS` = 20.
    - Ledger `wallet.h`: `MAX_N_KEYS_IN_WALLET_POLICY` = 15.
    - Coldcard ckcc `constants.py`: `MAX_SIGNERS` = 15 and `MAX_TR_SIGNERS` = 34.
- **Arithmetic re-run (python):** all correct.
  - Epoch limits: ⌊2²⁸/3⌋ = 89,478,485 and ⌊2²⁸/32⌋ = 8,388,608. Member (89,478,485, 0) has c = 536,870,910, and c + 1 = 2²⁹ − 1 fits.
  - Epoch-21 vector: slot 0 ends at epoch 30,440 (1,260,000 + 30,440·16,384 = 499,988,960). Slot 1 with j = 30,420 ends at epoch 20.
  - Hot-child odds: (t/16)¹⁶ gives 1.53·10⁻⁷, 1.00 %, 11.8 % and 35.6 %. Both lengths at t = 15 give 12.7 %. The truncated-geometric expected index is 0.33 at t = 4 and 2.84 at t = 12.
  - Scan time: 273 s + 51 s gives 4.56 and 5.41 min.
  - Carried-path bits: 87 bits for Pr 256 … 511 and 84 bits for Pr 128 … 255.
- **Bundle-list sort vector checked bit by bit:**
  - kind 0 is `00…`;
  - `A:84:0` is `10 0 0000 0 10 0000`;
  - the child entry is `10 0 0000 1 …`.
  - The entries are prefix-free. Varints compare in numeric order, because L grows with the value and the payload has no leading zero.

## Counts

**Critical 0 · Important 0 · Minor 8 · Nit 12.**

Every FOLD edit fixes its finding. I found no contradiction with an owner ruling. REC M3 now requires a new version value, and it keeps the field widths and layout, so it stays consistent with Q37's "no format change" in the sense Q37 uses it (widths). The new normative rules are precise and implementable. The findings below are gaps at the edges of those rules, one test vector that `create` cannot issue as written, and wording.

- **ALREADY-FIXED spot-checks (all true):**
  - FC N1: "≈ 102 days", line 5515.
  - PM-4: r26 M6, lines 2491 and 5730.
  - REC M2: `--seed-language` appears 29 times.
  - FUNDS M6 and FC M1: stress-2 I4 at the quick-mode text.
  - ENC provisional: Q25 "Keep all", line 7618.
- **REJECT (FUNDS BIP-85 base 8000 + k):** sound. It contradicts closed Q25 (indexes 0 … 15 reserved).
- **DEFER-OWNER calls:** sound.
  - FUNDS I5 would change the r21 I3 `hot` exception and its vector.
  - FUNDS M4's `--hot-index` would override Q25's "first free index".
  - ENC M4's Q17 downgrade touches a closed owner item.
- **Disposition-table counts:** verified at 51 rows (31 FOLD, 1 FOLD (part), 1 FOLD + DEFER (part), 15 ALREADY-FIXED, 2 DEFER-OWNER, 1 REJECT). Every Minor and Nit heading in the six reports appears in the table.

## Minor

### M-1. The entry-order check's timing ("after every other rule of the list") pulls a header check behind payload decode

- **Where:** line 1911, "a check made after every other rule of the list, so each refusal vector above refuses for its own reason".
- **Problem:** "every other rule of the list" includes the r25 M2 rule, "a child entry whose child letter is a seat's letter when that seat does not pass the hot-seat test". That rule is defined "structurally on the decoded md1 tree" (lines 1893–1897), so it can run only after the payload. §3 line 1706 says "The header's own decode rules apply as each field is read, in header order … the rules that need the payload follow in §4's layer order." Read literally, the order check must wait for the payload.
  - Take a card with an unsorted list and a later header fault, such as a bad rounds field. It then refuses at the rounds field in one port and at the bundle list in another.
  - Both ports refuse, but the refusal reasons differ, and so do the vectors' expected messages.
- **Fix:** replace "a check made after every other rule of the list" with: "checked when the list has been read, after the list's other header-level rules (count, kind 3, repeated entry, own set-id prefix, and the child-letter rules that need only the seat map), and before the next header field. The payload-dependent hot-seat rule runs later, in §4's layer order. So each refusal vector above refuses for its own reason."

### M-2. The epoch-21 vector cannot be issued with `--accept-set-end` alone, and its "template" is not a template

- **Where:** lines 2894–2899, "template `after(1260000)`, Δ = 16,384, row 1 `shift:+30420` (issued with `--accept-set-end`)".
- **Problem 1:** the far-lock guard (§6, lines 5326–5334) refuses, "unless given `--far-slot`", a row whose path opens 5 years or more later than at slot 0. A shift counts as j·Δ at 660 s (E28 §1 *default*). Here j·Δ = 30,420 · 16,384 blocks, which is far more than the 239,073-block threshold. A port that builds this vector with `create` is refused.
- **Problem 2:** `after(1260000)` alone has no key, so it is not an `mr` template.
- **Fix:** "Vector: the `owner-heir` template written out (`wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))`), Δ = 16,384, row 1 `shift:+30420` on the heir unit (issued with `--accept-set-end --far-slot`): …". The rest is unchanged, and the arithmetic holds (slot 1 ends at epoch 20, slot 0 at epoch 30,440).

### M-3. `--time` past 0x7FFF_FFFF is specified for height cards only; a time card's behaviour there is unstated

- **Where:** lines 5614–5620.
- **What the rule says:** `--time` takes any u32; the lock bound "applies to lock values only"; the vector is "on a height card".
- **The gap:** on a card with time locks, every time lock is at most 0x7FFF_FFFF (§5). Past 2038-01-19, every time lock is therefore behind the tip:
  - `current` finds no epoch "at least L away" for a time-locked slot;
  - `create`, `upgrade`, `member` and `address` meet only invalid or already-open time members.
  
  The spec does not say what `current` answers, or whether `create` must refuse a new time delta outright. Two ports can print different things: one says "no epoch", another answers the last valid epoch.
- **Fix:** add after the vector: "On a card with time locks, a tip time above 0x7FFF_FFFF finds no receivable epoch for a slot whose member carries a time lock. `current` says so ('slot s: every time lock of this set is before the tip; the set's time members ended 2038-01-19, §5') and answers only for the slots it can. `create` and `upgrade` refuse a time delta at such a tip, with no override (the §5 horizon refusal already fires; name 2038). A second vector: `current` on a time card at tip time 2,200,000,000."
- **Nit in the same place:** "applies to lock values only" should read "applies to lock values and `anchor_time` only". `--anchor-time` is bounded too (lines 2417 and 1738).

### M-4. The 16-entry refusal is written for `create` only, though `upgrade` takes the same bundle flags

- **Where:** lines 5949–5952, and Build impact item (10) at line 1235.
- **Problem:**
  - `mr upgrade` accepts `--bundle-card`, `--bundle-account` and `--hot-child` (line 6151), and §3 line 1905 says "`create` and `upgrade` write the entries". The 17-entry refusal is stated for `create` only, so an `upgrade` port may overflow the 4-bit count or truncate the list.
  - "<n> given" does not say whether a flag given twice is counted before or after merging. The spec never says whether `create` merges a repeated `--bundle-account` or refuses it; decode refuses repeats (line 1886).
- **Fix:** "`create` and `upgrade` refuse, before deriving anything, a list of more than 16 entries with that entry counted, after merging entries given twice (a repeated flag is merged and printed once)". Change build item (10) to "`create`/`upgrade`".

### M-5. `current`'s new `older()` lines ignore time-based `older()` and warn on the owner's own paths

- **Where:** lines 6537–6546.
- **Problem 1:** "N at 9 minutes per block" covers block-based `older()` only. A time-based `older()` (flag 1<<22, 512 s units, at most about 388 days, §10) has no block count, and a port might convert its value field at 9 minutes, which is wrong by a factor of about 1.05.
- **Problem 2:** the warning covers "every spending path … that has an `older()`" and suggests "use a to-deadline row". An owner path with a relative wait, such as a cold owner key after 30 days, then warns at every run with advice that fits only heir paths. The result is noise, and the same noise §6 elsewhere avoids.
- **Fix:**
  - "N is the lock's duration in days: a block `older(v)` at 9 minutes per block, a time `older()` at v · 512 s, rounded down as every printed duration (§6)."
  - "The warning fires for a path whose keys are not all the creator's (by the seat letters and the kit roles when the card's seat map gives them; otherwise for every such path, marked 'if this is an heir's path')."
  - Or, as the minimal fix: keep printing every path, but word the warning conditionally: "if this path is not yours: …".

### M-6. The JOURNEY M2 warning fires only "by fingerprint", which misses the case the finding was about

- **Where:** lines 6099–6104, "whose seed there is, by fingerprint, another seed".
- **Problem:** JOURNEY M2's harmful case is `--no-fingerprints`: `export` doubles its seatings, and `member`, `address` and `verify` refuse. That card has no Fingerprints TLV, so this warning cannot fire exactly when it matters. The hot-child counterpart at lines 4383–4388 has a letter-only fallback; this one has none.
- **Fix:** "… another seed, by master fingerprint (the sibling's Fingerprints TLV), or by xpub (`--sibling-keys`, derived from this card's seed at the sibling's path), '…' (the text as now); when neither decides and only the letter matches, 'seed <n> has letter <L>, as set <id>'s seat @j: if that seat's seed is not this seed, an heir holding both sets' plates holds two seeds of letter <L>; choose another letter unless the old seed's plates are gone'."

### M-7. "Take words 2–23 of a throwaway seed" gives no instruction to destroy it

- **Where:** lines 3387–3389 (PM-1 fold).
- **Problem:** the new lettered seed then shares 22 of its 24 words (242 of 256 bits) with the throwaway. The spec does not say what happens to the throwaway:
  - Coldcard, Passport, Jade, BitBox02 and SeedSigner keep a generated seed as the device's active seed, or show it for backup.
  - Anyone who later sees the throwaway (a backup sheet, a device not wiped, a photo) learns the new seed up to word 1, which is 7 unknown bits since the letter is public (§5c privacy), plus the checksum word, which is computed.
  - The cold seed then falls to a search of about 2⁷ to 2¹¹.
- **Fix:** append: "then wipe the throwaway from the device and never write it down, fund it or use it: its words 2–23 are 242 bits of the new seed, so whoever sees them later needs only word 1, whose block the letter already shows."

### M-8. The key-cap line omits Coldcard's classic-multisig cap of 15, and its "20 in `wsh()` miniscript" is unverified at Coldcard HEAD

- **Where:** lines 5770–5776.
- **Problem:**
  - Coldcard's `MAX_SIGNERS = const(15)` (ckcc-protocol `constants.py`, fetched 2026-09-29) bounds classic `multi`/`sortedmulti`. A 16-to-20-key `wsh(sortedmulti(…))` template, which is not miniscript, is refused by Coldcard. The printed line says "Coldcard at most 20 in `wsh()` miniscript", which such an owner reads as passing.
  - The "20" figure is cited to `descriptor.py` L222–224 in STRESS2-PROTOCOL. At Coldcard `master` those lines are descriptor parsing, and no literal 20-key limit appeared in `descriptor.py` or `miniscript.py`. It may have moved; re-verify before freezing.
  - `MAX_TR_SIGNERS = 34`, Ledger 15 and BitBox02 20 are confirmed.
- **Fix:** "Ledger registers at most 15 keys (`MAX_N_KEYS_IN_WALLET_POLICY`), BitBox02 at most 20 (`MAX_KEYS`), Coldcard at most 15 in a `multi`/`sortedmulti` (`MAX_SIGNERS`), <N, source> in `wsh()` miniscript and 34 in `tr()` (`MAX_TR_SIGNERS`)". Also re-read the Coldcard miniscript limit at a pinned commit and record the commit.

## Nit

- **N-1.** Line 4383: "the hot/cold guardrail **below** prints its letter-only line". The guardrail is defined above, at line 4241. Change "below" to "above".
- **N-2.** Lines 2081 and 3237: "84 below 256" is exact only for Pr 128 … 255, and Pr 64 … 127 gives 81. Write "84 for Pr 128 … 255, fewer below".
- **N-3.** When the hot child's letter equals a sibling card's seat letter held by another seed, two warnings fire: the FC M3 warning (lines 4388–4393) and the JOURNEY M2 warning (lines 6099–6104, "each seed of this card", which includes the hot child). Add to the JOURNEY M2 text: "(the hot child excepted: §5c warns for it)".
- **N-4.** Line 4303: in the `--hot-on` refusal's alternatives, "seed <L>'s, the parent's" can never fire. The other card's child letter cannot equal its parent's letter (decode rule, line 1891), and `--hot-child` must name that same parent (r22 M6, line 4349). Drop the alternative or mark it defensive.
- **N-5.** Line 6804: "every template with a lock, is miniscript" misses a lockless `wsh(multi)` template whose rows add a lock. Write "every member with a lock is miniscript".
- **N-6.** Line 6088: "each seat's full rebuilt origin path" is wrong for an `upgrade`d card without the path-convention flag, whose paths are explicit. Write "each seat's origin path (rebuilt under the path convention)".
- **N-7.** Lines 6094–6095: "treat rows whose hot lock expires as open to a thief of that plate" is unclear. Write "treat every member whose hot path is open, at once or once its lock expires, as open to a thief of that plate".
- **N-8.** Line 1938: the minimal-varint scope lists "the heights, rounds and bundle-list account numbers" but not the row arguments (waits and zigzag j/k, §5b line 3221), which are varints too. Add "the rows' arguments".
- **N-9.** Line 1999: "(the F-217 shape below) and whose payload exceeds 80 symbols". Say that the F-217-shaped template carries enough keys to pass 80 symbols, or give the template, so the vector exists.
- **N-10.** Line 4898: "keeps 128 random bits besides its chosen ones" should be "keeps at least 128 random bits". The cap is a floor (line 3348).
- **N-11.** The new key-count line counts the `UNSPENDABLE(liana)` key, but the adjacent Jade line counts "key placeholders" (line 5767). A 15-placeholder `-tr` template trips the Ledger line and not the Jade one. State one basis for both, or say why they differ.
- **N-12.** Disposition table: the ENCODING provisional row ("keep child ≠ parent letter out of frozen list") is marked ALREADY-FIXED. Nothing was fixed; the ruling made it moot. Write "ALREADY-FIXED (moot: Q25 ruled)". The same applies to FUNDS "Provisional: own letter never free (endorsed)".

## Not findings (checked and consistent)

- **U raw (lines 1686–1691):**
  - Consistent with 1 ≤ U ≤ 16 (§5a, line 2823), with §4's "more than 16 units" layer and with the later "U differs from the walk" check.
  - REVIEW-mr1-r8-breadth already assumed raw.
  - `10000` is 16 in 5 bits.
- **md1 versions {4, 8} (lines 2125–2133):** match md-codec v0.48.3 exactly. A version-12 vector refuses before md-codec and before the canonical-bytes re-serialisation.
- **Which form (lines 2002–2010):**
  - The ⌈total_bits/5⌉ ≤ 80 threshold matches `wrap_payload`. For 321 … 400 bits it gives a single string where `split` would give 2 chunks, which is md-cli's behaviour.
  - The chunk-set id source is correct.
- **Minimal varint:** "equal to `write_varint(value)`" excludes exactly the non-minimal LP4-ext forms that `read_varint` accepts.
- **Epoch bound, normative (lines 2706–2710):**
  - Consistent with §5 "Epoch e exists when it is within the index limit" (line 2732) and with the frozen branch formula.
  - The S = 3 example is right.
- **V10 (step 3):** now agrees with §5 (lines 2728–2744) and Q15. Line 2750's "ends only its own slot early" already said so.
- **REC M3:**
  - Consistent with the frozen per-member validity rule (line 2143) and the reserved-flag precedent (a new version value; the v1 decoder refuses first).
  - Q37 (line 7841) and §5 (line 2754) speak of field widths only, so there is no contradiction.
- **Bundle sort:**
  - The vector's order is correct bit by bit.
  - The existing refusal vectors (two child entries; a child letter on a `sortedmulti` seat) still refuse for their own reason under the order-last rule.
  - The set id omits the list, so only the digest is affected, as intended.
- **FC M3:** the odds are correct. "Seat letters of given cards do not make a letter not free" matches Q25's ruled base rule. The FOLD note declines to change that rule, which is correct.
- **PM-3:** BIP 388's disjoint-`<M;N>` requirement for a repeated placeholder is stated correctly. Warn-not-refuse is marked *open*.
- **PN-2:** 19534' is confirmed in BitBox02 source.
- **PM-1:** Krux's editor behaviour is confirmed.
- **FC M2:** matches the existing rescan text (lines 6867–6870, 7121).
- **PM-5:** the Q13 addition's facts are consistent with lines 7335–7336 and md-codec's Nunchuk 2.1.1 record.
- **Status block and Build impact:** match the diff. Every flag named in the new text (`--hot-on`, `--sibling`, `--bundle-card`, `--accept-set-end`, `--time`) exists in the §7 synopses.
