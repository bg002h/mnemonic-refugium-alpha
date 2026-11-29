# FIX: a plan's `hot-parent` may not be an heir (Brian 2026-11-19)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-19. STOP-1 fold (the `hot <L>` form): Claude Opus 5.5
(claude-opus-5-5), 2026-11-19.

Decision sources:

- The owner, Brian, 2026-11-19, verbatim: "Then modify plan grammar accordingly." He was answering the open question in
  the architect's W1T S34 report (coordinator `agent-reports/architect-w1t-s34.md`, "## Q1" L10-16 and "## Open
  question" L94).
- The facts: `design/SPEC_mr_sitting.md` §4.2 (L286) and §4.3 item 5 (L317-318) accept `hot-parent <person> heir`.
  But `mr create` refuses an heir role that lists the hot child's parent (`Error::HotParentHeir`, raised by
  `check_hot_parent_roles` in `crates/mr-codec/src/kits.rs` L2680-2697; `is_heir_kind` is true for `Heir` only,
  L131-133). So a real plan of that shape can never get a card. The architect ran both card mappings through
  `mr_codec::api::create`; a parent listed by creator, cosigner or executor mints.
- The coordinator, 2026-11-19, on this FIX's STOP-1 (section 9): "STOP-1 -> REFUSE. A `hot <L>` plan whose key L
  has `role heir` is refused at plan parse, exit 2, for the same reason as ST-PLAN-28", under Brian's ruling above.

Base: mr `origin/master` 4bb563414 (Rust 1.85.0). Line numbers are as they stand there. Texts are matched ignoring
line breaks and runs of white space.

Small-fix track: one value rule is added to the plan grammar and one check to §4.3 item 5, with two new refusals
(ST-PLAN-28 for the `hot ?` form's `hot-parent` line, ST-PLAN-29 for the `hot <L>` form; STOP-1 ruled by the
coordinator 2026-11-19, section 9) and one changed ST-FILE-09 rule text. One fixture changes. No flag or command is
added. The toolkit manual is unchanged (section 6).

Class: **plan parsing**, not funds-path. The change only stops a plan from being accepted. A plan of this shape could
never reach a card, because `mr create` already refuses it. No seed, key, path, derivation, card byte or hand-back
field changes, and no plan that can be minted today is refused by it. A refused plan exits 2 before anything is asked,
made or written (ST-FILE/ST-PLAN rules, §3.2).

## 0. What changes for the holder

A plan whose `hot ?` block has `hot-parent <person> heir` is refused when mr-sitting reads it, by `sit` and by
`verify`. The refusal is ST-PLAN-28, exit 2, nothing asked or written. `hot-parent <person> creator`, `cosigner` and
`executor` are still accepted. A plan of this shape could only come from a hand-written plan or an mr-gui that offers
an heir as the phone wallet's parent, which section 7 (2) closes. mr-sitting refuses it anyway, because it re-checks
everything mr-gui offers (§4.3 item 5).

The refusal text (new, the delegated wording):

~~~text
mr-sitting: plan <path> line <n>: hot-parent <person> heir: the phone wallet's parent cannot be an heir, because mr create refuses such a card; give the parent the role cosigner or executor, on this line and on its key ? block's role line
~~~

Why a new ST-PLAN row rather than an extended ST-PLAN-22. ST-PLAN-22 is a §4.3 cross-check: "names no brought key
of this plan". It runs only after the whole file has passed the grammar. The ruling puts the refusal in the plan
**grammar**. In this spec, a grammar value that has its own reason is a §4.2 **value rule** with its own ST-PLAN id,
raised where that line's ST-FILE-09 would be. ST-PLAN-10 (the coin), ST-PLAN-17, ST-PLAN-18 (`make grown seed`, a
well-formed value refused with a reason) and ST-PLAN-23/-24 all work this way. ST-PLAN-28 is a new id, the next
free one: 25 was never used and is left alone. Folding it into ST-PLAN-22 would make one id carry two causes at two
places in the order. ST-PLAN-22's text ("names no brought key") would also be false for an heir key that does exist.

How the text follows house style. It starts like ST-PLAN-22 with the value as given (`hot-parent <person> heir`).
The reason follows a colon, as ST-PLAN-20 has it. The reason names the rule the holder meets ("the phone wallet's
parent cannot be an heir") and why it exists ("because mr create refuses such a card"). The remedy ends the text:
the two roles that give a card (a card has exactly one creator, so a plan that has one cannot make the parent a
second), and both lines to change.

The `hot <L>` form (STOP-1, ruled: refuse, coordinator 2026-11-19). A plan whose `hot <L>` line names a key whose
`role` is `heir` is refused too, by `sit` and by `verify`: ST-PLAN-29, exit 2, nothing asked or written, at the
`hot <L>` line. `hot <L>` naming a creator, cosigner or executor key is still accepted. The refusal text (new, the
delegated wording):

~~~text
mr-sitting: plan <path> line <n>: hot <L>: key <L> has the role heir, and the phone wallet's parent cannot be an heir, because mr create refuses such a card; give key <L> the role cosigner or executor
~~~

Why a new id rather than ST-PLAN-28 widened, in one line: key L's role is known only by a cross-check against
another block, so the refusal is a §4.3 check beside ST-PLAN-21, and one id per reason at one place in the E-SIT-2
order (section 0 above) makes it a new id, ST-PLAN-29, the next free one.

How the text follows ST-PLAN-28's style. It starts with the value as given (`hot <L>`, as ST-PLAN-21 names it,
without the length). Since that value does not show the role, the reason first says where the heir is ("key <L> has
the role heir"), then the same rule and cause as ST-PLAN-28. The remedy ends the text, naming key L, because the
role to change is that key's `role` line.

Its place in the order follows from E-SIT-2 as it stands: item 5 names it right after ST-PLAN-21 ("key L exists and
its role is not `heir`"), so the item-5 order becomes ST-PLAN-21, -29, -22, -20. A `hot <L>` heir plan whose
`hot-holder` is not key L's person is ST-PLAN-29, not ST-PLAN-20, as a `hot ?` heir plan is ST-PLAN-28 before
ST-PLAN-20.

## 1. Spec delta (`design/SPEC_mr_sitting.md`)

### 1.1 §4.2 grammar, L286

Old:

~~~text
hot-parent <name> <role>          (exactly when `hot ?`)
~~~

New:

~~~text
hot-parent <name> <creator|cosigner|executor>   (exactly when `hot ?`; `heir` is ST-PLAN-28)
~~~

### 1.2 §4.2 "Values", a new bullet after the `<L>` in `key` bullet (L303-304), before the `hot` block bullet (L305)

New:

~~~text
- `hot-parent`'s role: `heir` after a good `<name>` is ST-PLAN-28 (Brian 2026-11-19, E-SIT-60: `mr create` refuses
  an heir role that lists the phone wallet's parent, so such a plan could never get a card). Any other bad
  `hot-parent` value (a bad `<name>`, a role not in the grammar, a missing or extra word) is ST-FILE-09 with the
  rule `hot-parent is a person's name and a role (creator, cosigner or executor)`.
~~~

### 1.3 §4.3 item 5, L317-318

Old:

~~~text
5. `hot <L>`: key L exists (ST-PLAN-21); `hot ?`: `hot-parent` names a `key ?` block's person and
   role (ST-PLAN-22).
~~~

New:

~~~text
5. `hot <L>`: key L exists (ST-PLAN-21) and its role is not `heir` (ST-PLAN-29); `hot ?`: `hot-parent`
   names a `key ?` block's person and role (ST-PLAN-22); that role is never `heir`, which §4.2 has
   already refused (ST-PLAN-28).
~~~

The rest of item 5, from "The parent key's person equals `hot-holder`", is unchanged.

### 1.4 §4.3 "Order (E-SIT-2)", L322: where ST-PLAN-28 sits in the order

Old (first sentence):

~~~text
§4.2's ST-PLAN-10, -17, -18, -23 and -24 are value rules:
~~~

New:

~~~text
§4.2's ST-PLAN-10, -17, -18, -23, -24 and -28 are value rules:
~~~

A new sentence goes at the end of the paragraph, after "(`<c>` in ST-PLAN-23's text is the network's).":

~~~text
A `hot-parent <name> heir` line is ST-PLAN-28 even when no `key ?` block has that person and role: being a value rule, it comes before §4.3's ST-PLAN-22.
~~~

The place in the order follows from E-SIT-2 as it stands, with no new rule. ST-PLAN-28 is raised at the
`hot-parent` line, in the `hot` block's line-by-line pass, after that block's ST-FILE-04, -05, -06 and -10. So:

- it comes after every refusal of an earlier block, and after an earlier line of the `hot` block (`hot`,
  `hot-holder`);
- it comes before a later line's value rule (`hot-seat`'s ST-PLAN-10, a `hot-path` line's ST-PLAN-23 or -24);
- it comes before all of §4.3 (ST-PLAN-26, -12, -11, -13, -27, -14, -15, -16, -19, -21, -29, -22, -20).

ST-PLAN-29 needs no change to this paragraph: it is a §4.3 id, and "within an item the ids in the order it names
them" puts it after ST-PLAN-21 and before ST-PLAN-22 and -20, since 1.3's item 5 names it there.

### 1.5 §4.3 "Lines (E-SIT-1)", L331

Old:

~~~text
- ST-PLAN-21: the `hot <L>` line. ST-PLAN-22: the `hot-parent` line. ST-PLAN-20: the `hot-holder` line.
~~~

New:

~~~text
- ST-PLAN-21, ST-PLAN-29: the `hot <L>` line. ST-PLAN-22, ST-PLAN-28: the `hot-parent` line. ST-PLAN-20: the `hot-holder` line.
~~~

### 1.6 §15 table, two new rows after ST-PLAN-27 (L1238), before ST-PLAN-W1 (L1239)

~~~text
| ST-PLAN-28 | E | `mr-sitting: plan <path> line <n>: hot-parent <person> heir: the phone wallet's parent cannot be an heir, because mr create refuses such a card; give the parent the role cosigner or executor, on this line and on its key ? block's role line` |
| ST-PLAN-29 | E | `mr-sitting: plan <path> line <n>: hot <L>: key <L> has the role heir, and the phone wallet's parent cannot be an heir, because mr create refuses such a card; give key <L> the role cosigner or executor` |
~~~

### 1.7 §18.1 fixtures, L1551-1553 (the `plan-hotq.txt` sentence)

Old:

~~~text
`plan-hotq.txt`: `plan-k.txt`'s block, then `hot ?`,
  `hot-holder dave`, `hot-parent dave heir`, `hot-taken none`,
  `hot-plate yes`, the four signet hot-paths (no length and no floor line).
~~~

New:

~~~text
`plan-hotq.txt`: `plan-k.txt`'s block with `role cosigner`, then `hot ?`,
  `hot-holder dave`, `hot-parent dave cosigner`, `hot-taken none`,
  `hot-plate yes`, the four signet hot-paths (no length and no floor line).
~~~

### 1.8 §18.2 rows

L1589, `ms_plan_hot_parent_missing`. Old:

~~~text
| ms_plan_hot_parent_missing | §4.3 item 5 | `hot E 12`; `hot ?` with `hot-parent erin heir` | ST-PLAN-21; ST-PLAN-22 |
~~~

New:

~~~text
| ms_plan_hot_parent_missing | §4.3 item 5 | `hot E 12`; `hot ?` with `hot-parent erin cosigner` | ST-PLAN-21; ST-PLAN-22 |
~~~

Three new rows go directly after it:

~~~text
| ms_plan_hot_parent_heir_refused | §4.2 (ST-PLAN-28), E-SIT-2, E-SIT-60 | `plan-hotq.txt` with dave's `role` and `hot-parent` role `heir`; that with `hot-parent erin heir`; that with its first `hot-path` `m/86h/1h/1h`; that with a 65-byte `<name>` | ST-PLAN-28 line 13 for the first three; ST-FILE-09 line 13 ending `: hot-parent is a person's name and a role (creator, cosigner or executor)` |
| ms_plan_hot_parent_other_roles_accepted | §4.2, E-SIT-60 | `plan-hotq.txt` with dave's `role` and `hot-parent` role `creator`, `cosigner`, `executor` in turn | each parses, `hot-parent` read as dave and that role |
| ms_plan_hot_letter_heir_refused | §4.3 item 5 (ST-PLAN-29), E-SIT-2, E-SIT-60 | `plan-full.txt` with `hot D 12` (carol's key, role heir) and `hot-holder carol`; that with `hot-holder alice`; `plan-full.txt` with `hot C 12` (bob's key, role cosigner) and `hot-holder bob` | ST-PLAN-29 line 35 naming D for the first two (before ST-PLAN-20 in the second); the third parses |
~~~

### 1.9 §20 Errata: a new entry E-SIT-60 after the section's last entry, "B51 widened" (L1875)

~~~text
- **E-SIT-60 (§4.2, §4.3 item 5, §15 ST-PLAN-28 and ST-PLAN-29, §18.1 `plan-hotq.txt`; Brian 2026-11-19, the `hot <L>` form coordinator 2026-11-19, FIX_hot_parent_heir)**: a plan's phone wallet parent is never an heir, whichever form names it. A `hot ?` plan's `hot-parent` role is creator, cosigner or executor; `hot-parent <name> heir` is ST-PLAN-28, a §4.2 value rule, exit 2. A `hot <L>` plan whose key L has `role heir` is ST-PLAN-29, a §4.3 item 5 check right after ST-PLAN-21, exit 2. Justification: `mr create` refuses an heir role that lists the hot child's parent (`HotParentHeir`, `check_hot_parent_roles`), whatever the plan form, so a plan with an heir parent could never get a card; the owner ruled "Then modify plan grammar accordingly", and the coordinator ruled that the `hot <L>` form is refused for the same reason. `plan-hotq.txt`'s dave becomes a cosigner (key and `hot-parent`), the role an heir parent would have taken on the card under the architect's W1T Q1 mapping. Rows `ms_plan_hot_parent_heir_refused`, `ms_plan_hot_parent_other_roles_accepted` and `ms_plan_hot_letter_heir_refused`.
~~~

### 1.10 §21 Build impact: a new item 22 after item 21 (L1938)

~~~text
22. A plan's phone wallet parent may not be an heir (E-SIT-60, Brian 2026-11-19; the `hot <L>` form coordinator 2026-11-19): `mr_codec::sitting::plan`'s `hot-parent` arm refuses `<name> heir` with ST-PLAN-28 and its ST-FILE-09 rule names three roles; its §4.3 item 5 check refuses a `hot <L>` whose key L has `role heir` with ST-PLAN-29, after ST-PLAN-21; fixture `plan-hotq.txt` to `cosigner`; rows `ms_plan_hot_parent_heir_refused`, `ms_plan_hot_parent_other_roles_accepted`, `ms_plan_hot_letter_heir_refused` (FOLLOWUPS `mr-hot-parent-heir`).
~~~

### 1.11 `design/TRACE_mr_sitting.md`

These rows change in their Run and Expected cells. The Covers cells stay as they are.

- L61 `ms_plan_hot_parent_missing`: Run cell "`hot ?` with `hot-parent erin heir`" becomes "`hot ?` with
  `hot-parent erin cosigner`". In the Expected cell's plan leg, "`plan-hotq.txt` with `hot-parent erin heir`:
  ST-PLAN-22 line 13 (`hot-parent erin heir names no brought key of this plan`)" becomes "`plan-hotq.txt` with
  `hot-parent erin cosigner`: ST-PLAN-22 line 13 (`hot-parent erin cosigner names no brought key of this plan`)".
- L60 `ms_plan_hot_holder_own_seed`: it carries the same leg-24 text, and the same two replacements apply.
- L93 `ms_file_refusals_exit_2`: "for thirteen refused plan texts" becomes "for fifteen refused plan texts".
- L127 `ms_sit_start_screen_hotq`: "`Brought seed (dave, heir)`, `Phone wallet seed (dave), from brought seed (dave,
  heir)`" becomes "`Brought seed (dave, cosigner)`, `Phone wallet seed (dave), from brought seed (dave, cosigner)`".
- The three new rows of 1.8 go after L61, as written there. Each gets this plan leg appended to its Expected cell:
  " Plan leg (FIX_hot_parent_heir): RED on master 4bb563414; see FIX_hot_parent_heir §3."

### 1.12 `design/PLAN_w1_sitting.md` (W1's plan: its legs are what the TRACE rows quote)

- L593 (`ms_sit_start_screen_hotq`): "`Brought seed (dave, heir)`, `Phone wallet seed (dave), from brought seed (dave,
  heir)`" becomes "`Brought seed (dave, cosigner)`, `Phone wallet seed (dave), from brought seed (dave, cosigner)`".
- L672-673 (leg 24): "`plan-hotq.txt` with `hot-parent erin heir`: ST-PLAN-22 line 13 (`hot-parent erin heir names
  no brought key of this plan`)" becomes "`plan-hotq.txt` with `hot-parent erin cosigner`: ST-PLAN-22 line 13
  (`hot-parent erin cosigner names no brought key of this plan`)".

### 1.13 `design/WORDING_REVIEW.md` (Part A): a new subsection at the file's end, after the WK-W8 block

~~~text
### FIX_hot_parent_heir (3 wordings, HPH-W1 to HPH-W3; one line each; Claude Opus 5.5 claude-opus-5-5, 2026-11-19)

- **HPH-W1** (mr-sitting `sit`/`verify`, a plan whose `hot-parent` role is `heir`, exit 2; SPEC_mr_sitting §15 ST-PLAN-28, new; Brian 2026-11-19 "Then modify plan grammar accordingly"; wording delegated to the FIX author; auto-approved): > mr-sitting: plan <path> line <n>: hot-parent <person> heir: the phone wallet's parent cannot be an heir, because mr create refuses such a card; give the parent the role cosigner or executor, on this line and on its key ? block's role line
- **HPH-W2** (mr-sitting `sit`/`verify`, ST-FILE-09's `<rule>` for a bad `hot-parent` value; changed: "(creator, cosigner, heir or executor)" loses `heir`; same source; auto-approved): > hot-parent is a person's name and a role (creator, cosigner or executor)
- **HPH-W3** (mr-sitting `sit`/`verify`, a `hot <L>` plan whose key L has `role heir`, exit 2; SPEC_mr_sitting §15 ST-PLAN-29, new; coordinator 2026-11-19 ruling on STOP-1, "refuse", under Brian's "Then modify plan grammar accordingly"; wording delegated to the FIX author; auto-approved): > mr-sitting: plan <path> line <n>: hot <L>: key <L> has the role heir, and the phone wallet's parent cannot be an heir, because mr create refuses such a card; give key <L> the role cosigner or executor
~~~

## 2. Code delta (what the build writes; file:line on master 4bb563414)

- `crates/mr-codec/src/sitting/plan.rs` L126-127, `RULE_HOT_PARENT`: the text becomes `hot-parent is a person's name
  and a role (creator, cosigner or executor)`.
- Same file, the `"hot-parent"` arm of the hot block's line pass (L451-461): before the arm that accepts
  `person_ok(p) && role_ok(r)`, a new arm. When the value splits at its first space into `p` and exactly `heir`, and
  `person_ok(p)` holds, it returns `plan_err(ln.no, …)` with ST-PLAN-28's reason. The reason is everything after
  `line <n>: `, with `<person>` = `p`. `at.parent` is already set by then (L452), as it is today. `role_ok` is
  unchanged: `role` lines of root and key blocks still take `heir`.
- Same file, §4.3 item 5's check (L763-779), the `HotParent::Letter` arm: where key L is found (L769, `Some(p) =>
  p`), a found key whose `role` is exactly `heir` returns `plan_err(at.first, …)` with ST-PLAN-29's reason (the
  `hot` block's first line, the `hot <L>` line, as ST-PLAN-21 uses), `<L>` = `letter`. It runs after the
  key-not-found refusal (ST-PLAN-21) is ruled out and before the holder check (ST-PLAN-20, L795-803). The comment at
  L763 becomes `// Item 5: ids 21, 29, 22, 20.`
- No other code changes. mr-sitting's `sit` and `verify` both read the plan through `plan::parse` and print its
  error as `mr-sitting: plan <path> line <n>: <reason>`, exit 2 (start.rs `ms_file_refusals_exit_2` shows this).

## 3. RED rows

The RED rows were run on master 4bb563414 as a scratch change in the worktree `/scratch/cache/wt-mr-fix-hot-parent-heir`.
The three new tests were added to `crates/mr-codec/tests/sitting.rs` as written in 1.8. The first two use a helper,
`hotq_role(role)`, which rewrites `plan-hotq.txt`'s `role ` line and its `hot-parent ` line to `role`, so the rows
hold before and after the fixture change. The third (R4, STOP-1) edits `plan-full.txt`, which this FIX does not
change; it was run on master 4bb563414 with only that test added.

| Row (test) | Command | Expected after the fix | On master (seen) |
|---|---|---|---|
| R1 `ms_plan_hot_parent_heir_refused` | `cargo nextest run --locked -p mr-codec -E 'test(/(^\|::)ms_plan_hot_parent_heir_refused$/)'` | PASS. (a) `hotq_role("heir")`: FileError line 13, reason `hot-parent dave heir: the phone wallet's parent cannot be an heir, because mr create refuses such a card; give the parent the role cosigner or executor, on this line and on its key ? block's role line`. (b) That with `hot-parent erin heir`: line 13, same reason with `erin` (ST-PLAN-28 before ST-PLAN-22). (c) That with `hot-path m/86h/1h/1h`: line 13, `dave` (before ST-PLAN-23). (d) That with a 65-byte name and `heir`: line 13, ST-FILE-09 ending `: hot-parent is a person's name and a role (creator, cosigner or executor)` | FAIL: `panicked at crates/mr-codec/tests/sitting.rs:1338:18: the plan parsed, but a FileError was expected` (leg (a): master accepts the plan) |
| R2 `ms_plan_hot_parent_other_roles_accepted` (control) | same filter with `ms_plan_hot_parent_other_roles_accepted` | PASS: for `creator`, `cosigner`, `executor`, `plan::parse` succeeds and `hot.parent` is `Brought { person: "dave", role: <that role> }` | PASS (a control: these roles are accepted today and stay accepted) |
| R3 `ms_file_refusals_exit_2` (changed; its new case) | `cargo nextest run --locked -p mr-sitting -E 'test(/(^\|::)ms_file_refusals_exit_2$/)'` | PASS. The new case `swap(&swap(&hotq, "role cosigner", "role heir"), "hot-parent dave cosigner", "hot-parent dave heir")` makes `sit` and `verify` exit 2 with stderr exactly `mr-sitting: plan <path> line 13: hot-parent dave heir: …` (R1's reason), no hand-back and no folder | FAIL, run as printed on 4bb563414 with section 4's fixture and section 5's test edits: `panicked at crates/mr-sitting/tests/start.rs:243:51: the case is refused by the codec: Plan { ... hot: Some(Hot { parent: Brought { person: "dave", role: "heir" } ...` (master accepts the plan); `1 test run: 0 passed, 1 failed, 231 skipped`, exit 100. With the fix applied: `5 tests run: 5 passed, 1562 skipped` (R1-R5's tests, R2 and `ms_sit_start_screen_hotq` included) |
| R4 `ms_plan_hot_letter_heir_refused` (STOP-1) | `cargo nextest run --locked -p mr-codec -E 'test(/(^\|::)ms_plan_hot_letter_heir_refused$/)'` | PASS. (a) `plan-full.txt` with `hot D 12` and `hot-holder carol`: FileError line 35, reason `hot D: key D has the role heir, and the phone wallet's parent cannot be an heir, because mr create refuses such a card; give key D the role cosigner or executor`. (b) `hot D 12` with `hot-holder alice`: line 35, the same reason (ST-PLAN-29 before ST-PLAN-20). (c) `hot C 12` with `hot-holder bob`: parses | FAIL: `panicked at crates/mr-codec/tests/sitting.rs:1338:18: the plan parsed, but a FileError was expected` (leg (a): master accepts the plan). Run with only this test added to master 4bb563414: `FAIL [   0.020s] (1/1) mr-codec::codec_tests sitting::ms_plan_hot_letter_heir_refused` |
| R5 `ms_file_refusals_exit_2` (changed; its second new case, STOP-1) | as R3 | PASS. The new case, `plan-full.txt` with `hot D 12` and `hot-holder carol`, makes `sit` and `verify` exit 2 with stderr exactly `mr-sitting: plan <path> line 35: hot D: key D has the role heir, …` (R4's reason), no hand-back and no folder | Masked by R3's case in the same test. Seen with R3's case left out (section 4's fixture, section 5's other edits): FAIL `panicked at crates/mr-sitting/tests/start.rs:238:51: the case is refused by the codec: Plan { ... parent: Letter { letter: 'D', ... }` (master accepts the plan); `1 test run: 0 passed, 1 failed, 231 skipped`, exit 100. With the fix applied and R3's case in: passes (see R3) |

Seen after the fix, the same scratch tree with section 2's code applied:

- R1 and R2: `PASS sitting::ms_plan_hot_parent_heir_refused` and `PASS sitting::ms_plan_hot_parent_other_roles_accepted`.
- By hand, the fixed binary on the master fixture (`hot-parent dave heir`):
  `mr-sitting: plan plan-hotq.txt line 13: hot-parent dave heir: the phone wallet's parent cannot be an heir, because mr create refuses such a card; give the parent the role cosigner or executor, on this line and on its key ? block's role line`,
  exit 2.
- With dave's role and `hot-parent` set to `creator`, `cosigner` and `executor` in turn, each printed the hand-back
  line above, exit 2: the plan passed in each case.
- R4 and R5 (STOP-1): `PASS … sitting::ms_plan_hot_letter_heir_refused` and `PASS … start::ms_file_refusals_exit_2`
  (its 15 cases).
- By hand, the fixed binary on `plan-hotd.txt` (`plan-full.txt` with `hot D 12`, `hot-holder carol`):
  `mr-sitting: plan plan-hotd.txt line 35: hot D: key D has the role heir, and the phone wallet's parent cannot be an heir, because mr create refuses such a card; give key D the role cosigner or executor`,
  exit 2. With `hot-holder alice` instead: the same line 35 text, exit 2 (ST-PLAN-29 before ST-PLAN-20). With key D's
  `role` set to `creator`, `cosigner` and `executor` in turn, each printed the hand-back line above, exit 2: the plan
  passed in each case.
- The full suites, `cargo nextest run --locked -j 8 -p mr-codec -p mr-sitting --no-fail-fast`, run once with the whole
  fix applied (section 2's code, both checks; section 4's fixture; section 5's test edits and three new rows), captured
  to a file: `Summary [ 188.845s] 1566 tests run: 1565 passed (5 slow), 1 failed, 1 skipped`. The run lists `PASS …
  sitting::ms_plan_hot_letter_heir_refused`, `… sitting::ms_plan_hot_parent_heir_refused`, `…
  sitting::ms_plan_hot_parent_other_roles_accepted`, `… start::ms_sit_start_screen_hotq`, `…
  start::ms_file_refusals_exit_2`. The one failure is `rootchild::ms_w1b_sit_locked_at_start` ("unlocked rw-p
  mappings: 7f63ee43a000-7f63ee43c000 rw-p"), a memory-locking check on `plan-k.txt`, which has no `hot` block and no
  line this FIX touches; run alone three times on the same tree it passed 3/3 (`1 test run: 1 passed`). It is a
  load flake, not this FIX; the build's gate run must still show it pass.

## 4. Fixture that changes

`crates/mr-sitting/tests/fixtures/plan-hotq.txt`. The file is read by `include_str!` in mr-codec's `sitting.rs` and
`sitting_s2.rs`, and by path in mr-sitting's `start.rs` and `sit_hot.rs`.

- L7: `role heir` becomes `role cosigner`.
- L13: `hot-parent dave heir` becomes `hot-parent dave cosigner`.

The replacement role is `cosigner`. The architect's W1T Q1 card mapping already put an heir parent on the card as
cosigner, so `cosigner` is the role this person would have had on a minted card. A cosigner is not heir-kind
(`is_heir_kind`), so `check_hot_parent_roles` passes for it. `cosigner` also keeps dave out of the creator slot,
which the fixture never gave him. The fixture stays valid: R2 parses it with `cosigner`, and `ms_plan_example_parses`
and `ms_plan_block_rules` pass on it. `plan-k.txt` and `plan-kb.txt` keep `role heir`: no `hot-parent` line names
them. No other fixture or plan text on master has `hot-parent <x> heir`; this was checked with
`git grep -n 'hot-parent.*heir'`. `plan-hotq2.txt` is not on master; it lives on the W1T branch (section 7 (1)).

Every run that reads the fixture is unchanged except for the role name, because the role is printed only where a
seed is named. The SEED B words, the child search, ST-HOT-*, I2's `hot` block and the hand-back are the same, since
the hand-back carries no role for the phone wallet seed. The run showed this: with the fixture changed, every
`ms_sit_hot_brought_*` row passed unchanged.

## 5. Tests that change on master (6 changed, 3 new)

Found by running. With section 2's code and section 4's fixture applied and no test edited, `cargo nextest run
--locked -p mr-codec -p mr-sitting --no-fail-fast` gave `1563 tests run: 1557 passed, 6 failed, 1 skipped`. The 6 that
failed are these (old and new texts):

1. `crates/mr-codec/tests/sitting.rs` `ms_plan_hot_parent_missing` (L1667-1682): `"hot-parent dave heir",` and
   `"hot-parent erin heir",` become `"hot-parent dave cosigner",` and `"hot-parent erin cosigner",`. The expected
   reason `"hot-parent erin heir names no brought key of this plan"` becomes `"hot-parent erin cosigner names no
   brought key of this plan"`.
2. Same file, `ms_plan_hot_question_grammar` (L1748-1796): `role: "heir".into()` becomes `role: "cosigner".into()`.
   In its two swaps, `"hot-parent dave heir",` becomes `"hot-parent dave cosigner",`, and
   `"hot-parent dave heir\nhot-floor-by-letter B=none"` and `"hot-parent dave heir\nhot-floor none"` become the same
   texts with `cosigner`.
3. `crates/mr-codec/tests/sitting_s2.rs` `probe_plan_hot_parent_bad_role` (L103-111): `replacen("hot-parent dave heir",
   "hot-parent dave wizard", 1)` becomes `replacen("hot-parent dave cosigner", "hot-parent dave wizard", 1)`. Its
   `contains("hot-parent is a person's name and a role")` assertion stays.
4. Same file, `probe_plan_hot_parent_65` (L113-125): `"hot-parent dave heir",` and `&format!("hot-parent {} heir",
   "a".repeat(65)),` become `"hot-parent dave cosigner",` and `&format!("hot-parent {} cosigner", "a".repeat(65)),`.
5. `crates/mr-sitting/tests/start.rs` `ms_file_refusals_exit_2` (L218-227):
   `swap(&hotq, "hot-parent dave heir", "hot-parent erin heir"),` becomes
   `swap(&hotq, "hot-parent dave cosigner", "hot-parent erin cosigner"),` (rustfmt may wrap it). A new case directly after it:
   `swap(&swap(&hotq, "role cosigner", "role heir"), "hot-parent dave cosigner", "hot-parent dave heir"),` (R3: the master fixture's shape; rustfmt wraps it), then a second new case,
   `swap(&swap(&full, "hot B 12", "hot D 12"), "hot-holder alice", "hot-holder carol"),` (R5; rustfmt wraps it).
   The cases go from 13 to 15, and the comment at L218 reads
   `// ST-PLAN: coin, hot parent, hot holder, hot floor, root numbering, grown letter A, letters, heir parent (hot ?, hot <L>)`.
6. Same file, `ms_sit_start_screen_hotq` (L425-426): `"Brought seed (dave, heir)",` and `"Phone wallet seed (dave),
   from brought seed (dave, heir)",` become `"Brought seed (dave, cosigner)",` and `"Phone wallet seed (dave), from
   brought seed (dave, cosigner)",`.

ST-PLAN-29's check breaks no existing test: in the full run of section 3 every existing test passed with it in
(the one failure is the unrelated flake named there), so no existing mr-codec or mr-sitting test relies on a
`hot <L>` heir plan being accepted.

Before the fixture change, with section 2's ST-PLAN-28 code only, 15 tests failed. Besides the six above, these failed because
master's fixture became unparseable: `ms_plan_block_rules`, `ms_plan_example_parses`, `probe_plan_hot_plate_no`, and
`ms_sit_hot_brought_{made_before, child, letter_taken, refusals, other_answer, not_child, 12_words, none,
parent_passphrase}`. All of them pass once the fixture changes, with no edit.

New: `ms_plan_hot_parent_heir_refused` and `ms_plan_hot_parent_other_roles_accepted` (R1, R2), in
`crates/mr-codec/tests/sitting.rs` after `ms_plan_hot_parent_missing`, with the `hotq_role` helper; and
`ms_plan_hot_letter_heir_refused` (R4, STOP-1) after them, on `plan-full.txt`.

Not changed: mr-cli tests. Every mr-cli test that pairs dave with an heir role is a `mr create --role` string, not a
plan, and none reads `plan-hotq.txt` (`git grep -n 'plan-hotq\|PLAN_HOTQ' -- crates`). `sit_brought.rs` L341-345,
`walk.rs` L151 and start.rs L179 (`Brought seed (dave, heir)`) come from `plan-k.txt`/`plan-full.txt`, whose dave is
not a `hot-parent`. They stay.

## 6. Toolkit manual

Unchanged. `docs/manual/src/40-cli-reference/46-mr-sitting.md` at toolkit `origin/master` 5afbdf4b quotes no ST-PLAN
text and no plan role. It names the ST-PLAN family only as an exit-2 class (L244). `45-mr.md` has no plan grammar.
This was checked with `git grep -n -i 'ST-PLAN\|plan-hotq\|names no brought key\|refugium-plan\|dave heir'
origin/master -- docs` in the toolkit, which returned only L244. `ci/toolkit-manual.rev` does not move. No `mr` or
`mr-sitting` flag changes.

## 7. Impact outside master: FOLLOWUPS lines (exact texts, appended to `design/FOLLOWUPS.md` by the build commit)

~~~text
- `mr-hot-parent-heir` (owed-to-build; closed by the GREEN commit of FIX_hot_parent_heir's build): a plan's phone wallet parent may not be an heir (Brian 2026-11-19; the `hot <L>` form coordinator 2026-11-19; SPEC_mr_sitting E-SIT-60, ST-PLAN-28, ST-PLAN-29, §21 item 22): the §4.2 value rule and the §4.3 item 5 check in `sitting::plan`, the ST-FILE-09 rule text without `heir`, `plan-hotq.txt` to `cosigner`, the six tests and three rows of FIX_hot_parent_heir §5. Owner: the FIX's build.
- `w1t-hot-parent-heir-practice` (owed-to-build; owner: W1T whole-diff; due at W1T's (mr#199, `build/w1t-tui`) next merge of master): master now refuses `hot-parent <x> heir` with ST-PLAN-28 (FIX_hot_parent_heir). W1T's practice plans `crates/mr-sitting/practice/brought-phone-1/plan.txt` and `brought-phone-2/plan.txt`, the plan text practice.rs writes (~L723), and the branch's `plan-hotq2.txt` write `hot-parent dave heir`, so they would be refused. Owed: those fixtures and the key ? blocks they name move to the new role; the architect's W1T Q1 rule ("a plan key of role `heir` that is the hot child's parent goes on the card as `cosigner`") and its spec text are removed, since no plan can carry such a key any more; the practice library is regenerated, and the practice rows re-run. W1T's `hot <L>` plans (practice `full-1` to `full-4`, `plan-full-hot-seat.txt`, and practice.rs's `hot {l} {len}` text) name key B (alice, creator) or C (bob, cosigner), so ST-PLAN-29 refuses none of them; checked on `origin/build/w1t-tui`.
- `rw-mrgui-hot-parent-not-heir` (deferred; owner: W2): refugium-wallet `design/SPEC_ui_refugium_wallet.md`, the plan export: mr-gui must not offer an heir as the phone wallet's parent (the `hot ?` form's `hot-parent` person and role, or, in the `hot <L>` form, a key L whose role is heir), since mr-sitting refuses such a plan with ST-PLAN-28 or ST-PLAN-29 (mr FIX_hot_parent_heir, E-SIT-60) and `mr create` refuses its card (`HotParentHeir`). The spec names where the choice is filtered and what the holder sees instead.
~~~

## 8. Gate (for the build)

The repo's phase-close list (CLAUDE.md "Process gates"): `cargo nextest run --locked`, `cargo test --locked --doc`,
`cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, the doc job, `bash
ci/repro/vendor-freshness.sh`, `python3 scripts/trace-quote-check.py`, and `bash scripts/spec-gate-mr-sitting.sh`.
The spec gate's check 5 needs ST-PLAN-28 and ST-PLAN-29 each defined once in §15. Its check 6 needs the three new
`ms_` names to be §18.2 rows. Then run the rows by exact name:
`cargo nextest run --locked -E 'test(/(^|::)(ms_plan_hot_parent_heir_refused|ms_plan_hot_parent_other_roles_accepted|ms_plan_hot_letter_heir_refused|ms_plan_hot_parent_missing|ms_plan_hot_question_grammar|probe_plan_hot_parent_bad_role|probe_plan_hot_parent_65|ms_file_refusals_exit_2|ms_sit_start_screen_hotq)$/)'`
matches 9. This FIX document carries no code block that a gate extracts. Its RED rows were run as stated in
section 3.

Not covered by anything above: whether mr-gui offers an heir parent (section 7, W2) and the W1T branch (section 7,
W1T).

## 9. STOPs (points the ruling does not decide; the coordinator rules)

1. **STOP-1: the `hot <L>` form. RULED: refuse (coordinator 2026-11-19).** The question was: the ruling covers the
   `hot-parent` line, which only the `hot ?` form has, but a `hot <L>` plan whose key L has `role heir` gives the
   same card that `mr create` refuses (`HotParentHeir` lists the parent letter whatever the plan form). The
   coordinator ruled it refused at plan parse, exit 2, for ST-PLAN-28's reason, under Brian's "modify plan grammar
   accordingly": no plan whose hot parent is an heir is accepted, whichever form names it. Folded as ST-PLAN-29, a
   new §4.3 item 5 id at the `hot <L>` line right after ST-PLAN-21 (section 0 says why a new id; 1.3, 1.5, 1.6, 1.8
   to 1.11, 1.13, 2, 3 R4/R5, 5, 7, 8). On master no fixture is of that shape: `plan-full.txt`'s `hot B 12` names
   alice, a creator.
2. None other. The code, the text, the replacement role and the order place are the delegated choices (brief:
   "Choose the code and text yourself"). The order place is not a separate choice: it follows from E-SIT-2 once
   ST-PLAN-28 is a §4.2 value rule (1.4).
