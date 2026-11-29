# REVIEW-mr1-r187: build readings of PR 44, Q1 to Q10

C / I / M / N = 0 / 1 / 5 / 3

## Scope

The round's diff, `git diff HEAD~1 -- design/SPEC_refugium_mr1.md` at
416e3a6 (branch `claude/project-thread-4ymwbf`): the status entry
"Build readings of PR 44, Q1 to Q10, §4, §5a, §7" (L4588-4659), the
§5a row-check edits (L7231-7262) and the §7 `export` edits
(L16154-16190, L16260-16268). Read in context: the PR 44 status entry
(L4170-4300); §4's decode order and the epoch-0 D rule (L6284-6380);
§5a *Rows must yield valid members* to §4's warning endings
(L7200-7285); §7 `export`'s empty-run refusal, invalid-card line,
emitted-member rule, "nothing to scan", target causes, *Members the
row check refuses* and "finds nothing" (L16100-16290); §7's `--keys`
merged-records hint (L12280-12295); the E45-era K! readings
(L2410-2470).

Sources checked: Bitcoin Core `src/script/script.h`
(`MAX_OPS_PER_SCRIPT` = 201), `src/script/interpreter.cpp` (the
`opcode > OP_16 && ++nOpCount > MAX_OPS_PER_SCRIPT` test sits before
the `fExec` branch, so unexecuted branches count; CHECKMULTISIG's key
count is added only when executed), `src/policy/policy.h`
(`MAX_STANDARD_P2WSH_SCRIPT_SIZE` = 3,600); the vendored
rust-miniscript at ff4732e on the build branch `claude/pr44-build`
(`src/miniscript/context.rs`: Segwitv0 size checks are global, run at
parse by `check_global_validity`; the op count is local, run by
`sanity_check`; Legacy refuses `pk_cost > MAX_SCRIPT_ELEMENT_SIZE`,
520, as `MaxRedeemScriptSizeExceeded`); the build's `guard.rs`
`check_member_tree`, `row_check_skip`, `threshold_epoch`, `eval.rs`
`member_analysis`, `is_size_error`, `walk.rs` `top`.

Checks run: every added line is at most 74 characters (awk); no
gendered pronouns in the added lines; quotes, backticks and
parentheses balance in each touched block; "No wire change." holds
(output texts and exit codes only).

Q2's arithmetic holds for P2WSH. With keys costing at least one
counted op per key (rust-miniscript's `sat_op_count` adds a multi's
executed keys) and a hash 39 bytes per 4 counted ops, the maximum is
near 3,050 bytes; without hashes (this release) near 2,300. Q4 holds:
§4 L6370 refuses at decode a slot table under which any member of
epoch 0 is invalid (decode order step 7), so `row_check_skip`'s
`!member_valid(0, s)` guard is unreachable. Q3, Q5, Q6, Q7 and Q8
match the surrounding rules; Q8's choice is deliberate and reasoned.

## Findings

### I-1 Q10: written-form skips drop "keep this card" on false grounds

L16161-16164 (and status L4639-4641, Build impact test L4655-4657):
the new line ends at "(named above)" "when the row check skips none of
them (a member with no script holds nothing)". The parenthesis is
true of a no-path row's members (Q6) but not of a written-form
failure, the other non-row-check skip. A written-form failure is an
internal error of this release (§5a, PR 41 (1)): the member's checked
form passes, and a release whose written form works writes, and its
owner may fund, that member. A narrowed `--epochs` run whose valid
members all fail the written form then tells the heir the range "is
scanned: each valid one is skipped (named above)" with no keep
advice, and the slot note ("internal error (a bug) ... please report
it") gives none either: the line can lead an heir to treat the range
as empty and the card as spent, the case the "keep this card" clause
exists for. The Build impact pins the shortened line in a test.
Fix: end the line at "(named above)" only when every skipped member
is a no-path row's; keep "keep this card: its skipped members may
hold funds" whenever a row-check or written-form skip is among them;
change the test to a no-path-only range, and add a written-form range
that keeps the clause.

### M-1 Q2 note: the row check names the size, not the op count

L7257-7261 ("already exceeds the opcode limit at epoch 0, the row
check names that sanity failure"), status L4602-4604. rust-miniscript
checks a Segwitv0 script's size globally at parse and its op count
locally in `sanity_check`; the build's `check_member_tree` tests
`size_error` before `sanity_error`. So when epoch 0's script is itself
over 3,600 bytes, the named cause is "its P2WSH script is over 3,600
bytes, which is not standard", not the op-count failure. Only an
epoch-0 script at or below 3,600 bytes that grows past it gets the
op-count cause. Fix: "the row check fails it at epoch 0 (naming the
size when epoch 0's script is itself over 3,600 bytes, else the op
count), and the slot is skipped from epoch 0".

### M-2 Q2 note: false for a bare `sh()` body (520-byte limit)

L7251-7262, status L4599-4608. The note says "the size case never
starts past epoch 0" and the search "here ... finds epoch 0". The
build admits a bare `sh()` miniscript body in the Legacy context
(`walk.rs` `top`: `Top::Script(&c[0], ScriptCtx::Legacy)`), where the
limit is 520 bytes (`MAX_SCRIPT_ELEMENT_SIZE`, consensus), far below
any 201-op bound. An `after()` height push grows from 4 to 5 bytes at
8,388,608, which a height anchor (allowed up to 499,999,999) and Δ can
cross within a slot's range, so a 517-520-byte `sh()` script can pass
at epoch 0 and fail at E_s, its threshold past epoch 0. The build's
search finds it, since `row_check_fails` is cause-agnostic. But a
port that trusts the note to drop the search would put those members
in a call that Core refuses, which is the r168 C-1 harm. Also, the
build classes `MaxRedeemScriptSizeExceeded` as a type error
(`is_size_error` matches only `MaxWitnessScriptSizeExceeded`), so the
cause reads "not well-typed: ...", against r171 M-4's rule for size.
Fix: scope the note to P2WSH ("a P2WSH script ... never starts past
epoch 0; a bare `sh()` body's 520-byte limit can, and the search
finds it"). Record the Legacy size cause's text as a FOLLOWUP or a
spec gap (no spec text names it).

### M-3 Q10: "(named above)" can point at nothing

L16161 and L16162-16166 with L16155-16156, L16182-16183. The line is
"treated as the invalid-card line is", which prints "at the heir
file's head". But per Q7 the "skipped: …" lines print after the
descriptor list, and a no-path or written-form cause is named only in
§4's warning or the slot note on stderr, never in the heir file. In
the heir file, "(named above)" points at nothing, and on stdout it
does too if the card line prints before the descriptor list. Fix:
"(named in this run)" or "(see the skipped lines)", or state that
the line prints after the skipped lines, and in the heir file below
them.

### M-4 Q10: missing-seat refusal versus the new line is unstated

L16158-16168 against L16102-16110. The headline rule refuses a card
"which emits none of them for want of a seat (judged over the targets
the row check does not refuse)". That parenthesis covers `--next`
targets, not range members skipped by the row check, a written-form
failure or a no-path row. In a range where every valid member is
skipped and a seat is also missing, both the missing-seat refusal
("no member of it derives from the keys and seeds given") and the new
line apply. The `--next` analogue says which wins (L16220-16225: the
missing-seat refusal "is never given for it", the missing-seat lines
still print). Fix: add the same for the range: the new line, never
the want-of-seat refusal, with the missing-seat lines still printed
for their remedy; and widen L16106's parenthesis to "the members and
targets no skip removes".

### M-5 Q10: the empty-run refusal's head blames the keys

L16140-16144 with L16166. In an empty run, the refusal is the
existing "nothing to export: no descriptor of the given cards, their
seatings or bundle entries derives from the keys and seeds given",
with the parenthesis swapped to "(each card's cause is named above)".
For a Q10 card the keys and seeds are right. Just after "keep this
card", an heir told nothing "derives from the keys and seeds given"
may go looking for other plates or seeds. The same holds for the
invalid-card case, but Q10 adds a case where every seat is filled.
Fix: give the cause-named form its own head, for example "nothing to
export: no member of the given cards is scanned (each card's cause is
named above)", or drop "derives from the keys and seeds given" when
no seat is missing.

### N-1 Q9: undecided seats labelled "missing"

L16263-16267. With undecided seats and no `--try-seatings`, the head
"no seating fills it (seats @<i>, @<j> missing)" names undecided seats
as missing. Their plates were given, and only their order is
undecided. The undecided-seats message corrects it, but the head on
its own misleads, and the text says nothing about a card with both
missing and undecided seats. Fix (if the build text may change):
"(seats @<i>, @<j> undecided)", missing ones named as missing; else
state that "missing" covers undecided seats.

### N-2 Q1: "(the build had printed none)" against "Build impact: none"

L4591-4594, L4647. "`export` now prints ... (the build had printed
none)" reads as a needed change, yet the Build impact says "(1) to (9)
none: each matches the build". Fix: "(the build before its PR 44 run
printed none)".

### N-3 Ragged line breaks; reason for the *default* not in §5a

L7234-7236 ("its first failure" on its own line), L7262, L16173-16175
("target the"), L16186-16188 ("descriptor"). Reflow. L7251's
"(*default* note, PR 44 build reading Q2)" gives no reason in §5a (the
status has "cheap, unit-tested, and right should a bound change");
copy the reason into §5a or cite the status entry.
