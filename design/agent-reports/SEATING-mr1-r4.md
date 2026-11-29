# SEATING-mr1-r4 — scoped re-review of the r3 seating fold

Target: commit a2445ef ("Fold seating review r3 into the mr1 spec"), answering
`design/agent-reports/SEATING-mr1-r3.md` against `design/SPEC_refugium_mr1.md`
§4 "Key seating must be unambiguous" and §7 `upgrade`/`verify`/recovery.
Questions: (1) does the fold close ST2-4, ST-7, ST3-1..ST3-6; (2) did the
fold add a defect (totality/determinism of the seating rule, consistency with
md's `satisfies` test and `--seat` syntax, upgrade witness flags vs §4).

Counts (NEW findings): 0C / 1I / 0M / 0N

Checked against descriptor-mnemonic (crates/md-cli/src): `seat/directive.rs`
confirms grammar `@i=<chunk-set-id>[#<k>]` (bare id refused as ambiguous only
on a genuine collision) — matches the fold's printed directive exactly.
`seat/disposition.rs` confirms B1's three tiers (wallet-confirmed /
shape-confirmed / unconfirmed-warning-never-refusal) computed against the
*composed* wallet's `WalletPolicyId`, which differs from (0,0)'s for any
other member — matches the fold's new "stock md reports the plates' stubs as
unconfirmed [for members other than (0,0)]; that is expected" sentence.

## Verdicts

| ID | Verdict | Note |
| --- | --- | --- |
| ST2-4 | **Closed** | Step (3) now reads "the remaining keys that satisfy the remaining slots go to them"; the terminal now requires "every slot is filled by a key that satisfies it." Traced through: by the time step (3) runs, any still-open fingerprint-declaring slot has zero satisfying candidates (steps 1/2 already claimed the unique satisfier, if any), so step (3)'s candidate pool for each origin is homogeneous (plain origin-match) and the ascending-order pairing is unambiguous — no heterogeneous-constraint matching problem is smuggled in. Terminal correctly refuses the unsatisfiable case instead of silently seating it. |
| ST-7 | **Closed** | Same text change closes the residue named in ST-7 (steps + terminal now enforce `satisfies`). |
| ST3-1 | **Closed** | Fold takes option (b): `create`/`upgrade` say to mint every plate with its fingerprint when the card declares one, and `verify --keys` fails on a plate that lacks one. This makes the failure explicit at admission time rather than at heir-recovery time, and (per ST2-4's fix) the rule now fails cleanly on a stray fingerprint-free plate instead of seating it and producing a directive stock `md` would refuse. See ST4-1 below for a residual introduced by this fix. |
| ST3-2 | **Closed** | `--seat '@i=<chunk-set-id>[#k]'` with "md's `#k` ordinal where chunk-set ids collide" — matches `seat/directive.rs`'s `@i=<id>#<k>` grammar. |
| ST3-3 | **Closed** | Added: "For members other than (0, 0), stock `md` reports the plates' stubs as unconfirmed; that is expected, because the stubs bind (0, 0)." Matches B1's disposition logic (computed against the composed, member-specific `WalletPolicyId`). |
| ST3-4 | **Partly closed — not closed** | §4/§7 now name the three witness flags (`--witness-md1`, `--witness-descriptor`, `--funded-address <addr> --index I [--change]`) and state the chain default ("on the receive chain unless `--change`"), closing the flag-naming and chain-naming parts. But §7's `upgrade` refusal list (still: unspecified origin / bindings differ from §4's rule / fails §4 admission / member (0,0) not byte-identical) was **not** amended to add "keyless card with no seating witness," which ST3-4 explicitly asked for. §4 states the refusal in prose, but §7 is the command's own definitive refusal enumeration and it still omits this case. |
| ST3-5 | **Closed** | "1,408 descriptors at range 1000, i.e. 1.408 M scripts in two `scantxoutset` calls" — consistent with the ≤1M-script batching rule and with the "six months (2 batches)" sentence a few lines later. |
| ST3-6 | **Closed** | "about 1 GB" now used in both the batching-bound sentence and stated consistently; no stray "a few GB" remains (grepped). |

## New findings

### ST4-1 — Important — §7's own `verify --keys` definition contradicts §4's new fingerprint-plate refusal

§4 now asserts: "`verify --keys` fails on a plate that lacks one [an origin
fingerprint]" for a card that declares fingerprints. But §7's canonical
definition of that flag is unchanged by the fold: "`mr verify <mr1> [...]
[--keys <mk1…|records>]` — re-reads an engraved card and prints the set id
and (0, 0) policy id; with `--keys`, checks each mk1 card's stub against it."
This sentence describes only a stub check — nothing about running the
seating rule or checking fingerprint satisfaction, and nothing that would
ever produce the "fails on a plate that lacks one" outcome §4 now promises.

§7 is the section that spells out each command's precise contract (it is
where ST3-1's own fix and ST3-4's flags were folded), so an implementer
following §7 alone builds a `verify --keys` that only checks stubs and
silently accepts a fingerprint-free plate against a fingerprint-declaring
card — exactly the case ST3-1 was filed to close. Two implementations (one
built from §4, one from §7) diverge on whether `verify --keys` refuses that
input, which is the same "two implementations disagree on a real set" shape
ST3-1 warned about, now relocated to `verify` instead of `create`/`upgrade`.

Fix: add one clause to §7's `verify` bullet — `--keys` runs the heir's
seating rule (§4) on the given plates and fails under the same condition
§4 states (a declared-fingerprint slot with no fingerprint-bearing
candidate), not only the stub check.
