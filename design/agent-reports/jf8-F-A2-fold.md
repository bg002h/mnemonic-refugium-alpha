# JF8 Part F: final review A2 fold (I-1)

Input: `design/agent-reports/whole-diff-mr-JF8-final-A2.md` (C0 I1 on `36f0d122`),
plus the coordinator's records-only addition from final review B2 I-1
(`whole-diff-mr-JF8-final-B2.md`, merged into this tree at `17c28ff8`).
Owner ruling in force: "Simplify first" (2026-10-07 01:37 UTC).

## Commits

Refugium, branch `jf8m` (local, not pushed):

| sha | what |
|---|---|
| `a9597198` | RED: rows |
| `42874537` | GREEN: source |
| `17c28ff8` | merge of origin `eb105d8b` (the B2 report) |
| `1a246a8a` | docs: TRACE, errata E58, FOLLOWUPS |
| this report's commit | the report |

Toolkit, branch `claude/project-thread-o0042a` in `tk-worktrees/jf7i` (local, not pushed):
`5fe12489`: `45-mr.md` lockstep.

## The fix (reviewer option (b))

- `Md1FingerprintsMixed` is now a plain refusal. Its exit code is 1, as before. It prints: "the md1's Fingerprints TLV declares no fingerprint for seat @1: this md1 declares master fingerprints for only some seats (it declares one for seat @0), and `upgrade` refuses it". It prints no md route, no `FP_i` and no "from its device record". Its field `route` is replaced by `declared`.
- The keyed seat's binding refusal (`uprun.rs`, PR 69 (4)) is also plain: "`@0=record 1`: its key does not satisfy seat @0 (the md1 card declares fingerprint deadbeef for it, and this key carries 472e815c)". Its tail is empty, with no route and no two branches. Exit 1, as before.
- `upgrade::md_route` is removed, since it has no caller left.

## RED evidence (`a9597198`)

12 rows were run against the old source; all 12 failed, and each failed for its own reason:
- 7 mixed-md1 rows (the 3 jf8_f_a2 rows among them) failed on the old text "`upgrade` keeps an md1's fingerprints … re-encode it … from its device record …", because the new reason or head was missing.
- 4 binding rows failed on "md encode" or "if 472e815d is" in the output.
- `jf8_pr63_2` and `jf8_e_pr67_10` failed with the new head missing.

The 3 new rows are in `crates/mr-cli/tests/jf8_f_a2.rs`, listed in `tests/all.rs`:
- `jf8_f_a2_1_p1b_mixed_md1_refused_plainly_naming_its_seats`: A2's P1 fixture (C-2 on a mixed md1, `--seat-map A,B`, no seeds) is refused with exit 1. It names @1 as left out and @0 as declared, gives the reason, and prints no route, no `FP_`, no "device record" and no bb5fc9ca.
- `jf8_f_a2_1_no_mixed_md1_refusal_prints_a_route`: covers every mixed fixture of the existing rows (`jf8_pr63`/`jf8_b_advice`, `m13b_fold_r10`, `jf6_items`, `jf8_e_pr67`, `jf8_e_pr69` testnet, mainnet and keyless, `jf8_f_pr71` r272) plus P1b. Each must exit 1 with its exact plain head. None may contain `md encode`, `md inspect`, `--fingerprint @`, `FP_`, `XPUB_`, `re-encod` or `device record`.
- `jf8_f_a2_1_keyed_seat_binding_refusal_prints_no_route`: DEAD, and C-2 with bb5fc9ca declared at @1 and the record of @1's key (seed A's, 472e815c) bound `@1=`. Both are refused plainly with exit 1 and no route.

Re-pinned:
- Six `jf8_e_pr69` (4) and (5) rows are renamed: `…_refused_with_the_md_route` → `…_refused_plainly`; `…_md_route_run_…` → `…_refusal_prints_no_route_and_the_right_md1_issues`; `…_5_mixed_refusal_names_the_source_and_the_route` → `…_names_its_seats_and_no_route`; both `…_mixed_route_run_on_{testnet,mainnet}_…` → `…_mixed_refused_plainly_on_{testnet,mainnet}_and_full_or_none_md1_issues`; `…_keyless_mixed_md1_route_prints_no_key` → `…_keyless_mixed_md1_refused_plainly`.
- Re-pinned in place: `jf8_e_pr69_4_mistyped_record_…`, `jf8_pr63_2_upgrade_mixed_md1_names_each_form` and `jf8_e_pr67_10_mixed_md1_refused_naming_its_seats_before_any_line`.
- Removed: `jf8_e_pr69_5_a_changed_md_command_is_refused_with_or_without_md`, together with the md-modelling helpers that only the route rows used.
- These rows now assert the seat and reason words and the exit code, and never the route.

One test-side correction was made at GREEN. The binding row's "before any line" check was dropped, because that refusal follows the run's preamble, which is unchanged. `m9_guard` `every_error` builds the new field.

## Sibling sweep

The grep covered `crates/*/src` for printed `md encode`, `--fingerprint @`, `FP_`, `XPUB_`, `md inspect` and `re-encod` (case-insensitive), at `36f0d122`+:

| Site (at the RED base) | Choice | Evidence |
|---|---|---|
| `crates/mr-codec/src/upgrade.rs:331-357` `admit` gloss + `error.rs:3392-3401` `Md1FingerprintsMixed` | (b) plain | `jf8_f_a2_1_p1b_…`, `jf8_f_a2_1_no_mixed_…` |
| `crates/mr-codec/src/upgrade.rs:378-401` `md_route` | removed | no caller after the two (b)s |
| `crates/mr-cli/src/create/uprun.rs:289-304` keyed seat's binding refusal (route + "if F is … re-encode" branch) | (b) plain | `jf8_f_a2_1_keyed_seat_binding_…` (DEAD and C-2 fixtures) |
| `crates/mr-cli/src/create/seedrun.rs:25`, `create.rs:3120` `FP_COST` | n/a | identifier only; the text prints no route |
| `crates/mr-codec/src/kits.rs:59,2276` `NOFP_LETTER_NOTE` | n/a | substring of an identifier; no route |

Why the binding site took (b) rather than (a): take a record that carries the md1's xpub but a mistyped fingerprint. Following the route's first branch issues a card that declares the typo, and nothing later checks it. So (a) cannot be shown for that site.

After GREEN, the same grep finds only the `FP_COST` and `NOFP_LETTER_NOTE` identifiers. No printed route remains.

The residue is unchanged and is now tracked as open:
- An md1 that the user re-encodes on their own initiative, rerun without `@j=`, still issues the wrong card (r262 M-1).
- No `mr` text leads there.

## Counts and gates

- `mr-gate` (final, at `1a246a8a`): fmt 0, nextest 0 (3436 passed, 31 skipped), doctest 0, clippy 0, rustdoc 0, vendor 0.
- Core rows (`scripts/regtest-spend/run.sh`, bitcoind 31.1): rc 0, 31 passed.
- No-tools run (`MR_TEST_MD_BIN=/nonexistent/md MR_TEST_MK_BIN=/nonexistent/mk cargo nextest run --locked --workspace`): rc 0, 3436 passed, 31 skipped.
- The 12 fold rows run by exact name: 12 matched, 12 passed.
- `python3 scripts/trace-quote-check.py`: 3375 rows, 0 new, 188 allowlisted, 0 stale, 0 unparsed. The allowlist is unchanged.
- TRACE "Counts per phase", re-summed by script:
  - JF8 281 → 283 (P 281 → 283);
  - Total 2,753 → 2,755 (P 1,149 → 1,151);
  - every row's columns sum to its Rows, and the columns sum to the Total;
  - 292 jf8 test fns and 292 jf8 row cells, with no orphans and no duplicates.
- Vectors: `mr vectors --out target/vec-a2` and `diff -r` against `crates/mr-codec/tests/vectors` were identical. Nothing to re-pin, and the scratch directory was removed.
- Toolkit `make lint` (MR_BIN = this tree's `target/debug/mr`): exit 0.

## Docs

- TRACE: a Part F sub-block "Final review A2 fold (I-1)" with 3 rows. The six renamed rows and three re-pinned rows were updated, the removed row deleted, and a counts note added.
- Errata E58: the subsection "Part F: final review A2 fold (I-1)", with the sweep table. It corrects the Part F PR 71 paragraph's "no remedy text now leads there".
- FOLLOWUPS:
  - The removed route is recorded as `superseded-by-fold-H`, in a new line "(6), the route itself" next to `mr-spec-pr71-build-items` (6), and on `mr-spec-pr69-build-items` (4) and (5).
  - B2 addition: a new open `v0.1-blocker` entry, `mr-fold-h-seat-advice-simplified`. It covers the ruling; every superseded item (the PR 70, PR 71 and PR 69 (4)/(5) routes, and the filed prescription Minors and Nits); the r262 M-1 residue; and the spec's "not yet built" texts. Its companion is the spec thread's fold H.
  - 11 `superseded-by-fold-H` Status lines now point at it.
  - `mr-pr70-prescription-n1` and `mr-pr71-prescription-n1` now say that their named functions (from the full-text build `3be2dfc7`) no longer exist, since they were removed at `1307d5de`. Each points at the current C-1 rows.
- Toolkit `45-mr.md`: both quoted refusals are replaced by the plain texts, and the FP_0 gloss is removed.
