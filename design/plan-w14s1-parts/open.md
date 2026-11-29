### 3.2 W14S1-PLAN-OPEN questions

**None.** The plan's authors met no point where the frozen spec is silent
or contradicts itself on what a holder sees or must do: every text, order
and refusal the build prints is the spec's (§11.1 items 1 to 6), and each
choice left to the plan is code-internal or a test's reading (§3.1). Step
0 counts the answered markers: `0` is expected.

### 3.3 Deferred minors

Every open `deferred-minor` the stage 1 build owns, decided: built here
(with its row or step), closed by a decision, or re-parked with a named
later owner (none left ownerless). The plan's first commit writes these
dispositions into FOLLOWUPS (§3.4); step 7 closes the built ones with
their GREEN commit. Re-graded (RULES, "re-grade deferred minors in touched
text"): this plan's own text changes are §11.1's list and status, TRACE's
*Rows stage 1 changes* paragraph and `stage1probe.py`'s comments; no open
deferred minor's text is among them, and none re-grades to Critical or
Important. The four sections' readings of the minors their texts carry
(AT87c's "leave <L> out" (r1 M1), a swapped root plate's exit 2 (r1 M2),
AT28's "never" under the bare union (r1 M7), the newest card's pointer (r1
M8)) each fail closed: no wrong card, binding or address, and no printed
command fails as printed (RULES' likelihood test).

| Entry | Item | Disposition |
|---|---|---|
| r1 | M1 | re-parked: the wording review, `design/WORDING_REVIEW.md` W14S1-WI1 |
| r1 | M2 | re-parked: the W-14 stage 3 spec (it changes `mr child`'s exit rule, C'-0) |
| r1 | M4 | built: `w14s1_later_card_line_later_card`, `w14s1_page_kept_as_lost_root_letters`, `w14s1_at47_line10_root_letters`, `w14s1_gone_seat_why_root_letters` run what they print |
| r1 | M5 | built: step 8 (T3g, walk 2b and the RPI texts in the toolkit chapter) |
| r1 | M6 | built: D10, `w14s1_hdr_cards_unchanged_at_31_or_less` |
| r1 | M7 | re-parked: the W-14 stage 2 spec (AT28's "never" sentence); the bare union's exit 2 pinned by `w14s1_at28_root_off_card_not_named` |
| r1 | M8 | re-parked: the wording review, W14S1-WI2 |
| r1 | N1, N2 | re-parked: the W-14 stage 2 spec (§3 prose) |
| r1 | N3 | built: `child.rs` grows every mask letter; `w14s1_child_walk2b_indexes` |
| r1 | N4 | built: D8, `w14s1_grown_g18_coin_refused` |
| r1 | N5 | closed: decided, `str::trim` kept |
| r2 | M1 | built: D14, `w14s1_common::with_root_letters` |
| r2 | N1 | built: D3 (`fi3_root_child.rs` at step W) |
| r2 | N2 | built: `w14s1_at47_root_line_last_value` names its fill |
| r2 | N3 | built: `w14s1_hdr_no_floor_refusal`'s Rule says what it checks |
| r2 | N4 | re-parked: the wording review, W14S1-WI3 |
| r3 | M1 | built: D4 |
| r3 | M2 | built: D14, `w14s1_root_letters_union` |
| r3 | N1, N2 | built: step H's doc comments; `GrownValue`'s derives |
| r3 | N3 | built: §3.4 (§11.1's status) |
| r4 | S1 M1, M2, M4, N1, N2 | built: D14 (`r3_stdin`); `w14s1_part1b_per_value` runs R3's command; D7; `contains`; the library legs build their requests |
| r4 | S1 M3, N3 | closed: decided (no failing input exists; the leg is kept as written) |
| r4 | S2 M1 to M5, N3, N4, N5 | built: D14, D12, D15, D13, D7, D6, D12, §3.4 |
| r4 | S2 N1, N2 | closed: as built; 36 line numbers measured by step 8 |
| r4 | S3 M1, N1, N3, N4 | re-parked: the W-14 stage 2 spec (§4, §9, §5e, §7 prose) |
| r4 | S3 N2, N5 | re-parked: the wording review, W14S1-WI4, W14S1-WI5 |
| final | M1 | built: §3.4 (the lists gain `fj3_proc_page_kept_as_lost`: 99 distinct, 96 TRACE rows, list (c) 75) |

### 3.4 The plan-owned edits (this PR's first commit)

Written by `design/plan-w14s1-parts/planowned.py` (each anchor asserted
once), on the base `96fcc847`; the build reads them as part of its base:

- **Fable final M1** (`w14-stage1-spec-final-deferred-minors`), its fix
  text verbatim: spec §11.1's measured paragraph and list (c) gain
  `fj3_proc_page_kept_as_lost` ("99 distinct, 96 of them TRACE rows";
  "(75: 74 by probe `c`, and `fj3_proc_page_kept_as_lost`)"), TRACE's
  *Rows stage 1 changes* the same ("(74 rows)"), and `stage1probe.py`'s
  measured line and "What it does not cover".
- **Review r3 N3**: §11.1's *Status* reads "reviewed (r1 to r4 and the
  final review) and frozen at `96fcc847`; built by
  `design/PLAN_build_w14-stage1.md`".
- **Review r4 S2 N5**: TRACE's "Of these, the 24 rows" names the three of
  the 24 that no probe fails.
- **FOLLOWUPS**: the dispositions of §3.3 (a **Dispositions** line in each
  of the four review entries); `w14-stage1-spec-final-deferred-minors`
  and `w14s1-runs-changed-allowlisted-rows` resolved (D11, §4.4); the new
  entry `api-stub-check-cli-stub-duplicates` (D16).
- **`design/WORDING_REVIEW.md`** Part B gains section "W14S1", the five
  wording issues §3.3 re-parks (W14S1-WI1 to WI5). The build adds no new
  user-visible wording: every text it prints is the spec's (WORDING_REVIEW
  Part A's W14S1-W1 to W46); D8's two `Error::Bip85` texts are codec-only
  and never printed by `mr`.

Measured after the edits, on the base: `trace-quote-check.py` "0 new, 214
allowlisted; 0 stale allowlist entries; 0 unparsed" and
`trace-runs-check.py` "0 new, 634 allowlisted; 0 stale … 0 not listed; 0
unparsed", both exit 0.
