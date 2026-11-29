# SEATING-mr1-r3 — scoped re-review of the r2 seating fold

Target: commit b86192c (fold of SEATING-mr1-r2 into `design/SPEC_refugium_mr1.md`
§4 "Key seating must be unambiguous", §7 recovery "Batches by script count").
Questions: (1) does the fold close ST2-1..ST2-6 and the carried ST-6 / ST-7 /
ST-1(upgrade); (2) did the fold add a defect.

Counts (NEW findings): 0C / 1I / 4M / 3N

Measured against descriptor-mnemonic (crates/md-cli/src):
- `--seat` exists on `md descriptor` (main.rs l.507-523) and `md address`
  (l.757-773), `value_name = "@i=CHUNK-SET-ID[#K]"`, repeatable, conflicts
  with `--template`. Parser `seat/directive.rs::parse`: `@` optional, id is
  the FULL five-hex-digit chunk-set id (prefix refused), optional `#<k>`
  1-based ordinal, and a bare id that auto-partitioned into several collided
  cards refuses as ambiguous. A directive narrows a slot's candidates and
  never adds an edge: the named card must still pass A2.
- A2 `seat/satisfy.rs::satisfies` (l.110-119): origin path must be equal;
  `(Some(want), Some(have)) => want == have`, `(Some(_), None) => false`,
  `(None, _) => true`.
- B1 `seat/disposition.rs`: stub dispositions wallet-confirmed /
  shape-confirmed / **unconfirmed (warning, never refusal)**, computed
  against the composed wallet's `WalletPolicyId` and the template id.

Arithmetic checked (timings taken as given):
- slope (462 − 173) s / 2 M = 144.5 µs/script; intercept 173 − 144.5 = 28.5 s
  (≈ 30 s); predicts 100 k at 43.0 s vs 42 s measured. Consistent.
- RAM 3.2 GB / 3 M = 1.07 KB/script; at the 1 M cap ≈ 1.1 GB.
- One week (Δ = 1,008, tip 900,000, first deadline 952,560, horizon
  584,400): e_hi = ⌈531,840 / 1,008⌉ = 528 → 529 epochs × 64 = 33,856
  descriptors = 33.856 M scripts → 34 batches; 33.856 M × 145 µs = 81.8 min
  + 17 min = 98.8 min ("about 100"). ✓
- One month (Δ = 4,380): e_hi = 122 → 123 × 64 = 7,872 descriptors → 8
  batches; 19.0 + 4.0 = 23.0 min. ✓
- Six months (Δ = 26,280): 1,408 descriptors → 2 batches; 3.4 + 1.0 = 4.4
  min ("about 4.5"). ✓
- 1,000 descriptors per call at ~0.5–1 KB each is well under 32 MiB. ✓

## Verdicts

| ID | Verdict | Note |
| --- | --- | --- |
| ST2-1 | **Closed** | Keyless upgrade requires a witness (keyed md1, descriptor, or `--funded-address … --index I`) and refuses without one. Each witness can fail on a wrong seating: keyed card / descriptor compare keys per `@i`; an address derived at index I differs under any seating that changes a script, and seatings that change no script (sorted groups) are harmless. Surface residue in ST3-4. |
| ST2-2 | **Closed** | `--as md1` adds no Fingerprints TLV, so fingerprint-free plates are not locked out of stock md's A2 by the export itself. |
| ST2-3 | **Closed** | No added TLVs, so the (0, 0) export is byte-identical and the policy id every stub / `--against` / `upgrade` check uses is intact. |
| ST2-4 | **Partly closed — not closed** | Failure terminal added; (1) and (2) now use md's satisfies test. Step (3) still assigns "within each origin" with no satisfies condition, and the terminal does not require each seated key to satisfy its slot. "conflicting fingerprint" is named as a failure, but no stated condition produces it. Example: slots `@0=[F/o]`, `@1=[G/o]`, `@2=[o]`; plates F, K, X, where K is not G. After (1), `@0←F`. (2) seats nothing. In (3), one reading seats K or X into `@1` with every slot filled and no failure, which stock md's A2 would refuse. The other reading fails. Fix: require "the key satisfies the slot" in (3) and in the terminal. See ST3-1 for the realistic case, which the fold's adoption of md's test newly makes reachable. |
| ST2-5 | **Closed** | Reading (b) stated; group defined by "every occurrence of each member placeholder inside that one group". |
| ST2-6 | **Closed** | Default `export` prints the rule's `@i=` list. |
| ST-6 | **Closed** | Directive syntax matches md-cli exactly (`md descriptor`/`md address --seat '@i=<id>'`). Because A5 only narrows, stock md accepts any seating where every seated plate passes A2. That holds whenever mr's rule obeys A2, which is the ST2-4 residue. Minor residue in ST3-2 and ST3-3. |
| ST-7 | **Partly closed** | Same residue as ST2-4: step (3) and the terminal lack the satisfies check. The rest is now operational: sequential steps, the terminal, and named gaps. |
| ST-1 (upgrade) | **Closed** | Via ST2-1's witness: the bindings are proven against the funded seating, then compared against the rule. |

Q2 checks requested:
- Step (1) with two satisfying keys: two distinct xpubs sharing
  (fingerprint, origin) require a 2⁻³² fingerprint collision, or duplicate
  copies of one plate, which "Duplicate keys are refused" catches. The slot
  is then left to (2)/(3) and the terminal. Deterministic enough. With zero
  satisfying keys, the slot falls through to (3), which is where the ST2-4
  residue and ST3-1 bite.
- Step (2) when two slots at one origin share one remaining key: sequential
  and simultaneous readings both end in the terminal failure (a slot
  unfilled, or a key used twice). The outcome is deterministic; only the
  named gap may differ.
- Can the witness check fail when it should? Yes. See ST2-1 above.
- "Bounds the extra node memory to a few GB": consistent as an upper
  bound, but the measured figure is about 1 GB (ST3-6).

## New findings

### ST3-1 — Important — a card declaring fingerprints plus fingerprint-free plates: the rule cannot seat a correct set, and `create`/`upgrade` cannot see it coming

The fold defines *satisfies* as md's A2, under which a slot that declares a
fingerprint is never satisfied by a plate without `origin_fingerprint`
(`(Some(_), None) => false`). mk mints such plates with
`mk encode --privacy-preserving`. The spec admits cards that declare
fingerprints: upgraded md1 cards carry whatever TLV they had, and §7
`create`'s sibling check reads "when both cards declare fingerprints". For
such a set, every slot that declares a fingerprint is unsatisfiable in (1)
and (2). Before the fold, (2) matched by origin alone and seated these
plates.

The heir's outcome now depends on how step (3) is read (ST2-4 residue):
- (3) unrestricted: the plates are seated by canonical order and the rule
  succeeds. But the printed `md … --seat` directives are refused by stock
  md (A2), contradicting "so `md` never has to guess" and the ST-6 claim.
- (3) restricted to satisfying keys: the rule fails on a correctly created,
  correctly engraved set, and the heir is pushed to `--try-seatings`.
  Whether `--try-seatings` ("every seating of the shared-origin slots") may
  place a non-satisfying plate is also unstated.

`create` and `upgrade` run the rule on the owner's inputs, often records
that carry fingerprints, not on the plates the heir will hold. Their "refuse
when the rule would seat differently" check therefore passes while the
heir's rule fails or diverges. Two implementations will disagree on a real
set.

Fix: state mr's own test for `(declared fingerprint, plate without
fingerprint)`, and make step (3), the terminal and `--try-seatings` use that
same test. Either:
- (a) treat it as satisfied by origin, and say that stock md cannot seat
  such a set, so `--as md1` must strip or omit the fingerprint for it; or
- (b) keep md's test, and have `create`/`upgrade` refuse, or warn loudly,
  when the card declares a fingerprint for any slot, telling the owner that
  plates for it must carry `origin_fingerprint`.

### ST3-2 — Minor — the printed `--seat` directive omits md's `#<k>` ordinal

md-cli's grammar is `@i=<id>[#<k>]`. A bare id whose plates auto-partitioned
into collided carriers refuses as ambiguous (directive.rs module doc). The
spec prints only `@i=<chunk-set-id>`. Two plates of one set can share a
chunk-set id if they were minted with an explicit `--chunk-set-id`, or by
chance at 20 bits. Stock md then refuses mr's directive. Fix: print the
`#<k>` form when md would label the card `<id>#<k>`, or say that mr refuses
or warns on colliding chunk-set ids among the seated plates.

### ST3-3 — Minor — the printed stock-md command warns on every correct plate for any member other than (0, 0)

§2 says mr never runs md's per-member stub check on members other than
(0, 0), "where every correct card would warn". The fold now hands the user a
`md … --seat` command for any member. md's B1 computes dispositions against
that member's `WalletPolicyId`, which differs from the (0, 0) id the stubs
bind, so every plate is reported **unconfirmed** (a warning, not a
refusal). The "every policy-id check still holds" sentence is true only at
(0, 0), and it reads as covering the directive path too. Fix: one sentence
saying that stock md reports the plates' stubs as unconfirmed for members
other than (0, 0), and that this is expected.

### ST3-4 — Minor — the upgrade witness is not in §7's `upgrade` synopsis or refusal list, and `--funded-address` does not name its chain

§4 introduces `--funded-address <addr> --index I` and two other witnesses
("a keyed md1 card, the wallet's descriptor") that have no flag. §7
`mr upgrade …` lists none of them, and its refusal list lacks "keyless card
with no seating witness". `--index I` does not say whether it means the
receive or the change chain. Two implementers will define different flags.
Fix: add the flags to the §7 synopsis, add the refusal, and either accept
`--change` or try both chains (both are equally strong witnesses).

### ST3-5 — Minor — the recovery example still says "one `scantxoutset` call"

§7 Default: "Δ = 26,280 … 1,408 descriptors at range 1000, one
`scantxoutset` call". That is 1.408 M scripts, which the fold's new ≤ 1 M
batching splits into 2 calls, and the fold's own sentence says "at six
months (2 batches)". Fix: "two `scantxoutset` calls".

### ST3-6 — Nit — "a few GB" is about 1 GB

1 M scripts × 1.07 KB (3.2 GB / 3 M) ≈ 1.1 GB for the measured 3-key
template. Say "about 1 GB for this template", as the time estimate is
qualified.

### ST3-7 — Nit — the one-week figure is the example's, not the worst case

§4 gives the one-week floor as "about 581 epochs, 37,184 descriptors",
while §7 uses 33,856 (the example's deadline offset). The worst case is
37.2 M scripts, 38 batches, ≈ 109 min. Either label the §7 figure "for the
example" or quote the bound.

### ST3-8 — Nit — §4 still lets `member`/`address` take records, which have no chunk-set id

§4's owner-side bullet (unchanged context) says `member` and `address` take
`@i=<mk1 or record>`. §2 says both require mk1 cards. The fold's `--seat`
directive depends on §2 being the true one, because a record has no
chunk-set id to print. Fix: drop "or record" for `member`/`address` in §4.
