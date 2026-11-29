r2: 0C/1I/4M/1N
**⚠ 1 Important (I-1 below)**

# Review: W1 spec PHASE-0 loop, round r2

Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), agent type reviewer, medium. 2026-11-15.
Read-only on /scratch/cache/wt-mr-refugium-os, head b42976bd2, mr master 4e927cc7. Fold under review: 47d6f68e3, a005aa08f, a78c38620 (Sonnet 5.5 medium), 7d36adfaa (Haiku 5.5 medium).
Not run: the spec gate (coordinator ran it: PASS); no row can run before the build (create --root-record, the new prompt do not exist at 4e927cc7). What I ran: clap behaviour of mr (arch-freeze-walk build of the same flag definitions) for the duplicate `--hot-child`, `--hot-record`'s required set, `--seeds` and `--passphrase` position (1-based, "seed 1 first").

## Findings

### I-1 (Important) Row `ms_rr_hot_search_refused` as printed fails with clap exit 2, not exit 1. Source: fold 47d6f68e3 (the row's text came from the architect's Q2, I-3 fix).
- Where: design/SPEC_mr_sitting.md:1535 ("J4 as a `--root-record` run with its hand-back's `child B` line and J4's flags, plus `--hot-child B:24` and B's child words in `--seeds`, no `--hot-record`"; expected "exit 1; stderr holds ST-RR-19").
- Fact: J4's own flags already hold `--hot-child B:24 --hot @2 --first-hot-child B` (`crates/mr-cli/tests/root_fixtures/mod.rs@4e927cc7:L646-663`, `j4()`; `Journey::create_args` appends `extra_args`). `--hot-child` is `Option<String>` (`create.rs@4e927cc7:L269`): a second `--hot-child B:24` gives "error: the argument '--hot-child <letter:12|24>' cannot be used multiple times" (run, exit 2).
- Failure: the row, built as printed, gets exit 2 and no ST-RR-19; the implementer must decide what "plus" meant (drop the flag, or strip it from J4). RULES "a RED row runs the printed command".
- Fix text (replace the cell): "J4 as a `--root-record` run with its hand-back's `child B` line and J4's flags unchanged (they hold `--hot-child B:24 --hot @2 --first-hot-child B`, no `--hot-record`), plus B's child words in `--seeds`". Keep the string `--hot-child B:24` in the row (gate check 11 needs it). The corrected command needs the build to run; the defect is certain without it.

## Minors
- M-1 (47d6f68e3) ST-RR-19's advice (:1215) says the four flags come "from the hand-back's `hot` block". `--hot-parent-fp` is not in that block (the block holds `hot`, `hot-parent-passphrase`, `hot-seat`, `hot-key`, §5:355-361; the fingerprint is key `<L>`'s `fingerprint` / the `child <L>` line), and when the hand-back has no `hot` block (a plan with no phone wallet seed, ST-HOT-03) there is nothing to give. Fails closed (clap/`create` refuse). Fix: append "(`--hot-parent-fp` is key <L>'s `fingerprint` line; with no `hot` block this run makes no hot child)". Add to FOLLOWUPS as `w1-spec-r2p-m1`.
- M-2 (47d6f68e3) `ms_rr_remint_grown_passphrase` (:1536) runs `mr child --letters D` only but passes B's words in `--seeds`; B's source (the sheet prints one `child of root <n>` line per seat, K67, `--letters {l}`) is not named. Say "`mr child --letters B` and `--letters D` as the sheet's two lines print them". Fails closed (test authoring).
- M-3 (pre-fold, E84 not touched by 47d6f68e3) SPEC_ERRATA_mr_v0_1.md:15718-15750 says "Every rule for 'a `--root` run' holds for it except: ..." and lists no hot-search refusal (ST-RR-19); a reader of the erratum alone would build hot search with `--seeds`. Add "a hot search (`--hot-child`, no `--hot-record`) whose parent letter has a `child` line is refused (exit 1, ST-RR-19)" to E84. Spec §14.4 is the authority, so Minor.
- M-4 (a005aa08f) E86 (errata :15788) still opens "B29 lets a grown seed carry its own passphrase" with no B51 narrowing; likewise §14.10's opening (spec :~985) "B29 lets a seed that `mr-sitting` grows have its own passphrase". Not wrong (mechanism) but a reader takes heirs as covered. Add "(B51: only the creator's own grown key, but `create` and `mr child` cannot tell a role)".

## Nits
- N-1 (47d6f68e3) §14.8 :899-901 lists the hot-search row after `ms_rr_hot_record_route` on the same bullet with a semicolon; fine, but §14.7's exit-1 list names ST-RR-19 and `w1-bi-16` text says "(hot search with a root-made parent ...)": consistent; no action. (Kept as a nit only that "root-made parent" in the row title vs "has a `child <L>` line" in the rule are two spellings of one test.)

## 1. Resolution table (r1 C/I of the phase-0 loop; B51/B52 in scope)
| r1 | Fold hunk | Status | Quoted line |
|---|---|---|---|
| I-1 heir plate check | B51 (a005aa08f): §8.4, §10, §14.4 | RESOLVED (moot by B51) | "a hand-back it writes never holds an heir's, co-signer's or executor's grown seed with one" (:829-831); `--seeds` bare derivation is right for every seed the sitting writes |
| I-2 creator's rehearsal of an heir's passphrase | B51, STOP-10 "stands" | RESOLVED | §22 STOP-10 "a root child with its own passphrase is its creator's, and the creator runs that rehearsal" |
| I-3 hot search, root-made parent | 47d6f68e3: §14.4 row, §14.7, §14.8, ST-RR-19, row | RESOLVED (with I-1, M-1 above) | ":818 hot search (...) where `<L>` has a `child <L>` line ... refused after the record check, exit 1, ST-RR-19, no card" |
| I-4 ST-RR-05 tie | 47d6f68e3: §14.2 + row tie case | RESOLVED | ":776 ... the first of these in file order of the line named; on a tie, the lowest-numbered item below"; row's tie: `child C` with no key C: items 2 and 4 name the line, (b) wins (case table below) |
| I-5 G_RS_REHEARSAL_BASE | 47d6f68e3: §19 :1580 | RESOLVED | "is the frozen J3 base's fold-J form of that line ...: unchanged" (gate checks fj3_kits L355, L388-394) |
| I-6 ST-C-08 "can" | B51 | RESOLVED (moot) | the regrow text's seeds are heirs' (none) or the creator's own (she types it); ST-C-08 keeps "if `mr child` asks ... (empty for none)" |
| I-7 four hot "no passphrase" texts | B51 §8.5 | RESOLVED (moot) | ":505 The phone wallet seed is asked no passphrase and has none (B51)"; §5 :373 "(the child has no passphrase, §8.5)" |
| I-8 no row runs the re-mint | 47d6f68e3: row `ms_rr_remint_grown_passphrase`, §14.8 | RESOLVED (M-2) | :1536; maps to ST-RR-17, ST-RR-18, ST-C-15 |
| B51 in §14.9 / phase-0 texts | none needed | RESOLVED | ST-C-03 "seed <L>'s own passphrase, if it was given one (empty for none ...)" and ST-RR-15..18, ST-C-08/13/17 say "if `mr child` asks"; true for the creator's key, harmless (empty) for others |
| B52 in phase 0 | 7d36adfaa touches §13.1 / §21 item 3 only | RESOLVED (sitting loop's text; phase 0 untouched, no `mr child` change) | ":697 `root` and `child` never use the TUI and print no ST-START-05" |

## 2. Create-input table (flags the fold adds or changes)
| Row / text | Command as printed | Checked against clap/`--help` | Result |
|---|---|---|---|
| ST-RR-19 advice | `--hot-record --hot-key --hot-parent-passphrase --hot-parent-fp` (+ the run's own `--hot-child`) | `--hot-record` requires_all hot_child, hot_key, hot_parent_passphrase (create.rs L285); `--hot-parent-fp` optional in clap | runnable when a `hot` block exists; M-1 |
| `ms_rr_hot_search_refused` | J4 flags + `--hot-child B:24` again | duplicate: "cannot be used multiple times", exit 2 | FAILS as printed, I-1 |
| `ms_rr_remint_grown_passphrase` | `mr child --network signet --letters D` (no card); `create ... --seeds B,D --passphrase 2=own-pass-D` | `--seeds` "seed 1 first", `--passphrase <n>=` by position, `mr child --letters` without a card | flags valid; B's words source unnamed, M-2 |
| `ms_rr_record_holds_together` tie case | edited hand-back | no CLI | text pin on parser output |

## 3. Case table (rules the fold adds or changes)
| Rule | Case | Decided output |
|---|---|---|
| §14.2 tie | `child C` in root `letters B,D`, no `key C` | items 2 and 4 name one line: item 2, form (b) |
| §14.2 tie | letters-line vs child-line items | different lines: file order decides |
| §14.4 hot search | `--hot-child L:n`, `child L` line, no `--hot-record` | exit 1, ST-RR-19, after the record check (also when L is not in `--seeds`; row has it in `--seeds`) |
| §14.4 hot search | `L` with no `child L` line | as shipped (needs `--seeds`) |
| §14.4 hot search | `--hot-record` route | as shipped (K58), `ms_rr_hot_record_route` |
| §14.4 hot search | no `hot` block in the hand-back, `--hot-child B:n` | refused; ST-RR-19's advice has nothing to give (M-1) |
| B51 | creator-owned grown key with a passphrase | minted as root child, §14.4 |
| B51 | heir/co-signer/executor/phone seed with a passphrase in a hand-back | never written by the sitting; `create` mechanism accepts it (J1p test) |

## 4. Consistency greps (old texts the fold replaced)
Grepped spec, errata, FOLLOWUPS for: "with its own passphrase" / heir+passphrase, "ST-RR-01 … ST-RR-14", "or seed <P>", "published test seeds", J4 flags. Survivors: E84 lacks ST-RR-19 (M-3); E86/§14.10 opening not narrowed (M-4). §21 item 16 "ST-RR-01 … ST-RR-14 and ST-RR-19" is consistent with §14 :724. Ordering of §14.8/§14.7 consistent. No stale "no `--hot-record`" hot-search text found. No `[seam]` finding.

## 5. Advice lens
ST-RR-19: followed literally in the case "hand-back has a hot block": runnable, binds the hot child the sitting made; `--hot-parent-fp` must come from key L's `fingerprint` (equals the `child L` fp, AW 12, with the passphrase the child was made with: correct value). No wrong card or seat binding reachable (clap/`create` refuse a missing flag or a mismatched fp). M-1 only. ST-C-03/04, ST-RR-15..18 unchanged by the fold; under B51 they stay true.

## 6. Rows that only pin text
`ms_rr_hot_search_refused` (runs a command: I-1), `ms_rr_remint_grown_passphrase` (runs commands, needs the build), tie case (parser output), `ms_rr_grown_passphrase_minted` and `ms_stop7_*` pin text plus a run where stated; unchanged from r1's account.

## Fold accounting
- 47d6f68e3 (Sonnet 5.5 medium): I-1, M-1, M-2, N-1 (1 I, 2 M, 1 N)
- a005aa08f (Sonnet 5.5 medium): M-4 (1 M)
- a78c38620: 0 in this loop; 7d36adfaa (Haiku 5.5 medium): 0
- pre-fold: M-3 (1 M; E84 untouched by the fold, so counted pre-fold)
Totals: fold commits 1 I + 3 M (M-1, M-2, M-4) + 1 N; pre-fold 1 M (M-3). Overall 0C/1I/4M/1N.

## Design concern (ungraded)
None new; `ms_rr_*` rows for the hot route cannot run until the build, as the fold report says.

Model: Claude Sonnet 5.5 (claude-sonnet-5-5).

0 / 1 / 4 / 1
