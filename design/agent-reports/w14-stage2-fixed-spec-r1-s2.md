r1: 0C/0I/1M/0N

Independent W14S2FIX specification review, round 1, Slice 2; 2026-10-31.

Reviewed candidate `7d83143a3b418b47d3c903ee460dffeeb394362f`, branch
`spec/w14-stage2-fixed-advice`, Git root
`/scratch/code/shibboleth/mr-w14s2-fixed-advice`, against merged PR124
`8bd88d90920cfcdea3447b6b8b6866dd3525c0b0`. The tree was clean on entry. Product
Rust, manifests, lock and toolchain are unchanged from the base. This report is
this slice's sole persistent review output and is left uncommitted.

Final persistence check: HEAD had advanced to
`0dd60f654767e5abe698f334fc0a6102d9f34bdc`, adding only the other slice's report
`design/agent-reports/w14-stage2-fixed-spec-r1-s1.md`. I checked the path diff,
not that report's content. A comparison excluding agent reports was empty, so
the exact candidate's reviewed inputs remain unchanged and this review remains
independent. The HEAD advance was not performed by this reviewer.

**Verdict:** no Critical or Important finding in this slice. The executable
inputs and acceptance work are feasible. One nonblocking clarification belongs
to the slim plan's RED/control accounting. This is not implementation acceptance
or a verdict on Slice 1's policy/authority review. The already recorded inherited
Critical `w14-fixed-refuge-migration-advice` remains open; expected absence of the
correction's implementation/tests is not counted again as a review finding.

## Scope and instruction loading

Read `/scratch/code/CLAUDE.md`, workspace `AGENTS.md`, target `CLAUDE.md`
(no target-root `AGENTS.md` exists), applicable report-directory guidance
(none additional exists), coordinator RULES, the assigned brief and
`briefs/architect-standing.md`. Read the Refugium architecture worktree's
AGENTS/guide/workflow, relevant source-map routes and delivery receipt. Read
architect disposition `044904fa`, original D1/D6/MD6 and stage allocation,
frozen design §6.6 and §10, the complete focused specification, all normative
correction hunks and dependent surrounding rules, the new TRACE block,
both named FOLLOWUPS, changed scripts/CI, preflight evidence and continuation
records. No other slice's report was read.

This slice checks implementability, test inputs, independent observations,
mutation obligations, inventory, execution debt and gate dependencies. It does
not duplicate the complete holder/policy case table assigned to Slice 1.

## Findings

### M1 [draft] — distinguish baseline RED tests from unchanged-behavior controls

**Location:** `design/SPEC_w14_stage2_fixed_advice.md:147`, `:150`, `:167`
and `:195`; matching recipient/recovery TRACE rows at
`design/TRACE_mr_v0_1.md:7832` and `:7835`.

Build impact (2) says to write the fourteen tests before implementation and
“prove their intended failures”; §6 asks the plan for RED reasons. Some required
results deliberately preserve working behavior: the known-heir external
destination/no-new-choice-line case and the compromised recipe with no ordinary
migration or choice line. They need not fail on the unmodified baseline. The
identity/current subassertions also already pass; their encompassing row can
still be RED if it separately asserts the corrected checklist.

I executed those control paths on the built candidate. Compromised member and
both of its extracted descriptor/policy reruns exited 0; the inherited external
destination remained and migration/choice lines were absent. Recipient-only
gift members at epochs 0 and 1 exited 0 with the inherited heir destination and
no choice line. FIXED/unmarked create inputs produced identical card strings,
set id and digest, and their `current` exit/stdout/stderr were identical.

**Why Minor:** §6 already delegates exact RED reasons and mutation assertions to
the reviewed plan; no product decision is missing, and no gate currently claims
fourteen baseline failures. The plan can resolve the wording without weakening
any acceptance result. Do not manufacture RED by making an unchanged-behavior
control fail on test setup, a missing binary or an unrelated assertion.

**Owning phase:** W14S2FIX slim plan, before its pre-implementation run is
accepted. Record each row's baseline disposition, actual reason and expected
observation. A suitable clarification is: “Register all fourteen rows before
implementation. Demonstrate the correction rows' intended baseline failures;
run unchanged-behavior controls successfully and retain them in every subsequent
gate. Report the exact selected total and the separate RED/control counts.”
The exact fourteen-row discovery obligation remains unchanged. Under the
standing Minor policy this does not require a specification fold or another
review round on its own.

No C/I exact-fix requests. Round 1 attribution: one draft Minor, no inherited
new finding; this is not a review-response fold.

## Independently measured evidence

The successful build command was
`PATH=/home/bcg/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$PATH CARGO_TARGET_DIR=/scratch/cache/w14-stage2-typed-target cargo build --locked -p mr-cli`.
It exited 0, dev profile with optimization and debug information, and the
resulting binary reported `mr 0.1.0-dev (7d83143a)`. No source mutant or scratch
product build was made in the shared target.

The shell's default `/usr/bin/cargo` is the system toolchain and initially
rejected `+1.85.0` with exit 101. The existing `/scratch/code/papercuts.md`
describes this PATH issue. The successful command above selected the actual
1.85.0 toolchain; the initial invocation is not candidate build-failure evidence.

| Check | Result and limit |
| --- | --- |
| `python3 -IB scripts/test_w14s2_fixed_spec.py` | 8 tests, PASS, including the checker's negative probes. |
| `python3 -IB scripts/check-w14s2-fixed-spec.py` | PASS: five normalized logical advice texts, frozen preamble, fourteen named/spec-kind/phase-matched rows. |
| `python3 -IB scripts/trace-quote-check.py` | 4,392 quoted-table rows; 194 allowlisted missing quote pieces; 0 new misses, 0 stale entries, 0 unparsed. |
| `python3 -IB scripts/trace-runs-check.py` | 842 printed rows: 208 recognized executions, 627 “runs nothing printed”, 7 missing tests; 634 allowlisted misses, 0 new/stale/unparsed. The six correction exceptions are a subset of the seven missing tests, not the entire repository total. |
| Exact focused inventory, independently parsed | 14 unique names: O5/W6/P1/A2. No `w14s2_fixed_*` test definitions exist yet, as expected at specification phase. |
| Product comparison, base to candidate | No changes under `crates/`, `Cargo.toml`, `Cargo.lock` or `rust-toolchain.toml`. |
| Whitespace | `git diff HEAD --check` exited 0 before report persistence. |
| CLI help | `create`, `member`, `address`, `current`, `upgrade`, `lost-or-stolen`: exit 0 on the built candidate. |

I did not rerun the full Rust suite for counts. The author preflight's 22/65
quote/runs self-tests and 41/52 docs/run-decision self-tests are author evidence,
not fresh local executions claimed by this review.

During review the controller supplied final-head CI evidence. I read
`/scratch/code/shibboleth/refugium-coordinator/coordinator/evidence/w14-fixed-advice-spec/ci-7d83143a.json`:
it names PR125 and the exact candidate, with SUCCESS for fmt, manual lint,
clippy, Linux, Windows, docs, Core 31.1 regtest, run decision, TRACE and vendor
freshness; macOS is SKIPPED. This is an inspected coordinator receipt, not a
second independent live query of GitHub. It validates the specification
candidate's existing code/gates, not the fourteen future correction tests,
their mutants or the future changed manual.

## Executable input table

The sources behind this table are the built help and the argument definitions
in `crates/mr-cli/src/{create,member,address,current,upgrade}.rs`, plus the
executions below. “Required” includes semantic admission requirements beyond
clap's usage line. All review inputs were published Q fixtures on **signet**;
no real wallet, node, signature or transaction was used.

| Operation | Required inputs / substitutions | Observed or implementation consequence |
| --- | --- | --- |
| FIXED/unmarked/mixed `create` | Template/preset or a shapes file; explicit signet and height/time; compatible seat records and fixture seeds; roles; sibling/path-history declaration. `--shapes` supplies its own slots/deltas and conflicts with global template/table flags. Q's 12-word seeds need the numbered create consents. | Coordinator `create.json` replay, with the shapes path relocated to its preserved evidence file, exits 0. The unchanged conflict is visible. |
| Shapes with a recipient-only branch | Distinct admitted templates; correct stored-seat origin paths; creator/gift roles and `--accept-creator-cannot-spend` where that admitted fixture requires it. | Multi-shape Q variants and an isolated recipient-only gift were admitted. Copying Q's original seat-1 record into a one-seat shape is not valid: its stored seat is 0. |
| Later-card `create` | Valid predecessor/chain; `--addendum-to` with `--shapes`, or the chosen `--supersedes` form; lineage/room, other-card/addenda declarations, seats and applicable consents from the existing later-card helpers. | Source feasibility checked in `CreateArgs` and existing chain helpers. I did not execute a new later-card fixture. The plan still must select an admitted fixture and exact inputs. No new FIXED inference or flag is needed. |
| `upgrade` | Positional md1, signet, tip, slots, explicit height delta where the md1 supplies none, seat keys/seeds and roles. An unkeyed md1 also needs a seating witness: keyed md1, descriptor, or address plus its index/change selector. | The public md1 from baseline create upgrades successfully with its derived receive-index-0 address as witness and `--delta-blocks 52560`. The witness is a derivation check, not proof the address was funded. |
| `member --for-spend` | Card strings, explicit epoch, slot, height and time; signet; `--shape` for the intended nondefault shape; usable seed or mk1-plate evidence for each needed seat. For descriptor/policy reruns retain the source's flags and evidence. | Epochs 0/1/2 run successfully. `--for-spend` retains the parser's required tip fields while bypassing the receive-time deadline/horizon checks. |
| Owner / heir / unknown member variants | Owner: Q_A plus the other seat's mk1 plate. Heir: Q_H plus the owner's plate. Unknown: both public mk1 plates and no seed. Chunked plate strings must remain separated, in one value or admitted consecutive values. | All three execute at source epoch 0, slot 0. They reach the expected pre-correction owner, heir and unknown destination branches. Raw public records alone do not replace member's required plate/seed evidence. |
| `address` | Card, epoch, slot, **index**, height, time, signet and full key evidence; `--change` selects change; `--shape` selects the refuge. Intentional `--accept-deadline` for the same requested old epoch where required; `--accept-tip` for the published synthetic future tip. | Receive/change at epochs 0/1/2 exit 0. Removing deadline consent at epoch 0 exits 1; omitting index is a usage error, not a destination test. |
| `current` | Card, signet, height, time and **lead**; same shape/slot selection and tip consent for the comparison. It needs no FIXED flag or kit metadata. | FIXED/unmarked cards with identical tip/lead return identical output and exit 0; at height 1260000 with lead 30, current slot-0 epoch is 1. |
| Compromised recovery recipe | Member inputs above plus `--for-spend --compromised`. For its printed descriptor/policy reruns substitute each `GIVEN_SEED_n` with the corresponding published test seed, retaining commas/separate seed numbering and all source flags. | Both extracted printed MR commands run with exit 0. No new choice line or ordinary migration item is expected; the external destination rule is retained. |
| `lost-or-stolen` if a future fixture uses it | Positional card and ITEM, height/time, signet, explicit held-seat facts and required chain cards. A generated successor needs the separate create inputs its placeholders name. | Help/source inspected; not executed here. It is not necessary merely to reach member's compromised recipe. |
| Core recipe execution | Watch-wallet/RPC state and completed wallet/input/destination/fee placeholders, beyond these MR-only probes. | No live Core operation was performed. Preserve existing isolated Core coverage; changed Core command construction would separately owe execution. Successful member/address derivation is not a signed spend. |

The source sites already have the information needed for the correction:
`app/create.rs:3692` retains per-shape FIXED metadata; the old axis-only push is
at `:4806`, and typed callback capture is at `:4845`. `member.rs:684` onward
selects holder context and invokes `handout::spend_recipe`; that function already
receives the evaluator and source epoch/slot (`handout.rs:1191`). Inserting the
line before step (1) and changing the shared destination text needs no public
enum variant, field or function-signature change.

## Fixture measurements and independent policy observations

These establish input/observation feasibility, not corrected behavior. Temporary
shapes variants were passed through memory-backed file descriptors; no fixture
or product file was written. Public mk1 plates were generated in memory by
executing the baseline create output's two `mk encode` commands.

Successful create cases covered: single FIXED, single unmarked, two distinct
FIXED shapes, FIXED plus unmarked, FIXED plus two distinct unmarked shapes,
all-epochless with FIXED, all-epochless without FIXED, epochless shape 0 plus
FIXED axis-bearing shape 1, and an isolated recipient-only FIXED gift. Shared
seats did not prevent the multi-shape fixtures from being admitted. These were
input probes; the candidate still prints its old advice.

For the published revocable gift, both descriptor entries independently contain
the expected absolute lock. All six index-0 addresses below were obtained by
executed address operations; `--change` was used for the second column of
addresses, rather than inferring it from receive output.

| Source epoch / slot | Receive and change `after()` | Receive address, index 0 | Change address, index 0 |
| --- | --- | --- | --- |
| 0 / 0 | 1260000 / 1260000 | `tb1qu6m7mz9rxfwxyhu9t72hj0ega4lv504y9cg9lp6ynp9f96p5wunqsjch8k` | `tb1qflshleryduukc8dgr7p7ap4qzyzgj0cslquuqjkfs38e0ajar7ysfc6l6y` |
| 1 / 0 | 1312560 / 1312560 | `tb1qvs48wvxqx7tyqryap59p3prfk2e0nvzkc6ua9epvlt7fjacwlwwquq4hcu` | `tb1q9vews7e3s8f5p3zje40s5tda8ms8upr0e08cjnthardjtyj0jw6s5r4nqm` |
| 2 / 0 | 1365120 / 1365120 | `tb1q2f44mmfc85f3upunrc9hlsmncatnv0rjenggexu46px8rek68pnqg3easq` | `tb1qunkdmaggz7wyklfg0guqhp0rzscq0pn3wn9d4dusxevxnwsl64zsa4qllw` |

The tip was height 1260000, time 1960000000. The source-epoch address without
deadline consent refused with exit 1 and `deadline: height 1,260,000 (reached)`;
adding consent admitted the same epoch. A separate request for slot 1 refused
with exit 1 because this fixture has only slot 0. That demonstrates a distinct
unmasked refusal, not the optional example of a real slot with nonreceivable
paths; the plan must select the particular distinct-refusal case it promises.

The isolated gift used the published Q_A key at stored seat 0 and a seatless
creator plus gift role. Its members at epochs 0 and 1 both exited 0, retained
1260000/1312560 in both descriptors, and used the inherited known-heir external
destination with no choice line. The revocable gift's recipient-only holder
case was separately reached with Q_H and the owner's public mk1 plate.

Exploratory input errors were not hidden or graded as defects: a one-seat gift
initially reused Q's seat-1 origin record and was correctly refused; an initial
plate adapter joined two chunk strings without a separator and was refused;
an initial recovery adapter failed to substitute the comma-joined seed
placeholder list and was refused. Correct stored-seat records, space-separated
chunks and per-seed placeholder substitution made the intended runs succeed.
The upgrade first refused for a missing seating witness, then for its missing
height delta; supplying both produced exit 0 and its old unqualified migration
item, with no FIXED note. None required changing candidate code.

The relative-output-age qualification in focused §2 agrees with the primary
[BIP 68 specification](https://github.com/bitcoin/bips/blob/master/bip-0068.mediawiki#specification),
which I opened during review: its relative constraint is measured against the
spent output's age. Preserving a descriptor's epoch cannot by itself preserve
the age of a newly created output. No transaction-level timing proof is claimed
by the descriptor/address observations above.

## Exact owned acceptance inventory

Each row below is one named compiled test, regardless of its number of cases.
Thirteen belong to a registered CLI integration module; only typed parity is
assigned to codec `tests/api.rs`. The ten historical W14S2API rows are separate.

| Exact row | Kind | Feasibility and acceptance observation the build must retain |
| --- | --- | --- |
| `w14s2_fixed_all_fixed` | O | Single/two-shape inputs admitted. Independently assert exact per-shape items, order, retained kit notes and no ordinary item; kill the unconditional axis-only checklist mutation. |
| `w14s2_fixed_eternal` | O | Unmarked input admitted; multiple distinct shapes use the same admitted shapes machinery. Assert one unprefixed complete qualified item, including kit-choice condition. |
| `w14s2_fixed_mixed` | O | Two/three-shape shared-seat inputs admitted. Assert eligible numbers and item order independently; include epochless-FIXED attribution case, not merely any-FIXED/any-axis booleans. |
| `w14s2_fixed_epochless` | O | Pure epochless fixed/unmarked and mixed epochless/axis inputs admitted. No blanket “old baseline must fail” assumption for the pure controls; the mixed card requires changed advice. |
| `w14s2_fixed_gift_destination_runs` | W | Published gift operations run. Bind the chosen source epoch to actual advice and compare both descriptors/address operations independently; hard-coding a correct address without observing advice is insufficient. |
| `w14s2_fixed_birthday_destination_runs` | W | Epoch 1/2 descriptors and addresses run. Assert source epoch 1 and reject both 0 and 2; the zero-substitution mutant must fail an actual assertion. |
| `w14s2_fixed_recipient_gift_runs` | W | Isolated gift and revocable-gift recipient cases run. Preserve inherited heir classification, opening facts and external destination; execute source/recovery operations. See M1 for unchanged-behavior controls. |
| `w14s2_fixed_owner_destination_runs` | W | Owner branch reached with one seed/other plate. Require exact line, placement/count, source epoch/slot and destination clause. Use source different from current when proving the current-epoch mutation fails. |
| `w14s2_fixed_unknown_destination_runs` | W | Plates-only branch reached. Execute both admitted ordinary choices using full inputs, retaining the heir alternative and independent expected policy. |
| `w14s2_fixed_compromised_runs` | W | Compromised member plus both printed MR reruns execute. Preserve external destination, signing paths and lock fields; no migration/choice line. This is a preservation control, not proof a correction already exists. |
| `w14s2_fixed_address_refusal` | P | Deadline refusal/consent and separate invalid-slot refusal measured. Require the chosen distinct refusal and no retry under another epoch/shape/slot. |
| `w14s2_fixed_typed_parity` | A | Existing codec `TypedIo`, `typed_parity` and stack helper support API/callback observations. Complete CLI comparison needs the additional runner arrangement described below. Independent strings precede parity checks. |
| `w14s2_fixed_card_current_unchanged` | A | Identity and current byte equality measured. Keep metadata-differentiated kit/checklist assertions as well; equality alone is not correction acceptance. |
| `w14s2_fixed_later_metadata` | O | Witnessed upgrade executed; later-card input path source-checked. Both missing old metadata and available current metadata must be covered without inferring a historical FIXED bit. |

The promised mutations are implementable without altering any address algorithm:
restore the unconditional create advice; remove the owner/unknown FIXED
limitation(s) or substitute current for the concrete source epoch, as their rows
require; substitute epoch zero for the nonzero birthday case. The plan must
name exact mutations and failing assertions, distinguish separate owner and
unknown coverage, and reject build errors/zero selections as mutation kills.
No compiled mutation acceptance is claimed in this specification review.

## Legacy quote and printed-command debt

The candidate strands precisely five unchanged legacy quotes and owns their
removal explicitly in focused §8(4) and FOLLOWUPS. Four of these already have
printed-command execution debt; the fifth currently has neither a printed-row
classification nor a run exception.

| Legacy row | Current runs classification | Required build disposition |
| --- | --- | --- |
| `m11_member_migrate_on_spend_text` | printed; `runs nothing printed` | Re-quote, update expectation, execute the relevant advice/printed command and remove both exceptions. |
| `jf15_member_forspend_migrate_every_run` | printed; `runs nothing printed` | Same; keep its heir/owner/plates-only cases. |
| `jf15_member_forspend_heir_sweep_line` | printed; `runs nothing printed` | Same; retain heir/external-destination and non-heir comparisons. |
| `jf15_member_forspend_cosigner_no_heir_line` | printed; `runs nothing printed` | Same; preserve its quorum/co-signer cases. |
| `jf15_member_forspend_heir_line_any_min_lead` | not listed; no run exception | Re-quote and remove its quote exception; preserve lead cases and obey classification checks if its new row becomes printed-command advice. |

The run checker expressly recognizes execution of any printed command, not
necessarily the row's own (its header, N3). Thus a passing checker alone cannot
discharge the relevant destination observation. Existing extraction/paste
helpers at `crates/mr-cli/tests/m11_member.rs:1878` and `:1935` show how complete
MR recipe reruns can be executed; preservation of those tests does not by itself
remove any of the four specific legacy exceptions.

The six new missing-test exceptions have one owed item each in FOLLOWUPS. The
first five W rows may receive the narrowly authorized partial-advice exception
only when real member/address execution and independent policy assertions
exist but are not recognized statically. The compromised row must drop its
exception by following a complete printed recovery command. The build may add
no legacy run exceptions. This allocation is coherent and feasible.

## Static gate, CI dependencies and remaining implementation notes

`check-w14s2-fixed-spec.py:40` checks the frozen preamble hash, five advice
blocks against the normative body using the established Markdown/whitespace
normalization, fenced-block exclusion, exact row names/kinds/multiplicity/phase
and new TRACE quotes. Its assertions do not claim to compare full acceptance
prose or validate a fixture. The shell gate adds the quote/runs checker tests,
live checks, docs guard and whitespace check. Its explicit static-only caveat,
focused §8 and preflight all keep these separate from runtime acceptance.

TRACE CI runs the new self-tests and alignment checker directly. Its push/PR
filters include the focused spec, normative spec, TRACE, both new Python files,
the quote-check dependency and the existing runs/test inputs. Consequently the
new Python steps' actual input files trigger the workflow. The shell wrapper
itself is not invoked there; this is an orchestration distinction, not evidence
that CI ran the whole local wrapper. The main CI docs classifier excludes only
reports/FOLLOWUPS, so the actual spec files are not hidden as docs-only changes.

The following are ungraded plan/acceptance notes, not additional findings:

- **CLI parity ownership:** codec `api.rs:380`'s `typed_parity` compares typed
  versus old API/callback outputs, not an external CLI. The CLI-side
  `tests/api_parity.rs:53` already has the Cargo-built binary runner. With the
  new row assigned to codec, the plan must explicitly arrange the CLI leg
  (for example through the existing CLI parity companion) and tie it to this
  candidate. Never silently use the installed `mr` or count API/API equality
  as CLI parity. This is feasible and §8 already delegates execution helpers
  to the plan; no public API change is needed.
- **Compiled discovery:** the specification gate inventories text, not linked
  tests. Register the CLI module in `tests/all.rs`; count fourteen exact compiled
  row names across both packages, execute them, and check expected results and
  zero skips. Do not combine the ten accepted W14S2API names into this tally.
- **Full acceptance:** retain the complete owning-repository gates, existing
  Core execution coverage, literal advice execution and independent final-diff
  review. Final-head CI of this spec does not satisfy future changed-runtime
  acceptance or make these six missing-test exceptions disappear.
- **Manual/dependencies:** toolkit's matching mr chapter is still owed, with
  its reviewed merge before MR's manual pin update. The later GUI still waits
  for this accepted correction and the separate public-plan analysis API.
  Current status/FOLLOWUPS records do not claim either dependency is closed.
- **Policy boundary:** dependent normative migration prose and the complete
  ordinary/heir/compromise journey judgment remain Slice 1's assigned review.
  The successful fixture probes here do not resolve such semantic questions.

For deferred-item regrading, the touched generic migrate-on-spend sentence
reaches `mr-jf8-round-r1-A-n3` (`FOLLOWUPS.md:1725`, post-E_0 fallback wording).
It remains an inherited nonblocking note for this test/gate lens: this candidate
does not add a fallback executor or change the underlying refusal, and the
recorded item supplies no newly demonstrated false PASS or accepted wrong
destination here. I did not broaden the task into unrelated legacy recovery,
Unicode, seed-handling or GUI follow-ups. Slice 1 owns the advice-policy
assessment of the retained surrounding migration wording.

No product edits, commits, pushes, live-node operations or long-lived jobs were
performed. The reviewed candidate is unchanged; only this report is persisted.

## Controller update: bounded coverage implications of Slice 1

After this report's initial persistence, the controller supplied Slice 1's
summary: 1C/1I/1M concerning retained unconditional migration/deadline advice and
the retired-page owner selector/precedence. I did not read that report or
re-perform its policy audit. These findings remain the other slice's findings;
this report's 0C/0I is not permission to pass the combined review gate while
they remain open. The following source-checked coverage implications should
accompany their response fold:

1. **Deadline advice needs an observable acceptance result.**
   `handout.rs:228`'s `deadline_current_line` is appended to the address refusal
   by `app/address.rs:168`. It can print a current-epoch command even when the
   tested request itself fails. Therefore the measured exit-1/no-address result
   is insufficient to verify corrected advice. Strengthen
   `w14s2_fixed_address_refusal` to assert the relevant complete refusal/remedy
   wording decided by the policy fold, and execute any retained printed
   command with its full inputs. Keep the refused source request and intentional
   same-source consent case distinct. The FIXED/unmarked `current` equality
   control cannot detect an unconditional hint: both inputs can produce the
   same bad hint and remain equal. Include the corresponding address-helper
   consumers in the exact tests-that-change inventory if their text changes.
   This adds no new policy decision or request to change card-only current.
2. **Updating the old destination substring is not the retired-page test.**
   `fold_j_pages.in:389` branches in prose on the member destination wording.
   The existing `fj3_proc_page_heir_chain` test reaches the owner/co-signer
   branch at `crates/mr-cli/tests/fj3_pages.rs:396`, currently asserting the old
   `DESTINATION is the address ... gave` substring at `:405`. The focused
   spec already lists `fj3_pages.rs` among tests to update, but replacing that
   assertion alone would not validate the policy fold's new selector or
   retirement precedence. Preserve the actual retired-card/chain/holder
   fixture and require its page instruction to select the intended live-card
   destination, with the required admission inputs, while the external heir
   route remains separate. Keep the shared destination-string oracle
   `jf3_3_spend_recipe_destination_texts` and page-level behavior checks
   distinct: the former can pass while page prose still selects no branch.

If the response fold adds/reassigns acceptance rows rather than extending
existing cases, update the focused/TRACE inventory, checker expectation,
classification/debt ownership and compiled-count obligation together. If it
extends existing cases, preserve the fourteen named-row count and record the
new cases explicitly. These are overlap/coverage notes for the existing Slice 1
findings, not duplicate Critical/Important findings in this slice.
