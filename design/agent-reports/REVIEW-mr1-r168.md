# REVIEW-mr1-r168 — "Four build readings: decode's slot note, skipped members, member's check order, `--sibling-keys` texts"

C / I / M / N = 1 / 3 / 7 / 2

Scope: the uncommitted diff to `design/SPEC_refugium_mr1.md` (status entry
~L4154-4202; §2 ~L4700; §5a ~L6755-6868; §6 ~L11111; §7 `--keys`
~L11336-11416; §7 `decode` ~L13653; §7 `member` ~L13950). Build claims
checked against `origin/claude/project-thread-o0042a` @ faf495957.

## Critical

**C-1. Deriving a row-check-failing member puts a descriptor Core refuses
into `export`'s batched scan calls, so the change can hide every member's
funds, and the new warning "so its funds are found" is false.** Most row-check
failures are miniscript Core will not parse: timelock mixing (the build's own
test case `m11_cli_rowcheck_fail_skip_named`), malleability, ill-typing,
resource limits at E_s, and a misplaced `sortedmulti`. Core's descriptor parser
rejects any miniscript that is not sane ("… is not sane: contains mixes of
timelocks …", "is invalid", "needs witnesses that may exceed resource limits").
§7 `export` (L14474-14481, L14956-14959) puts **every** member of the run into
one `scantxoutset` main call per batch, plus a probe call, and the same goes
for `importdescriptors`. One unparseable descriptor fails the whole call. §7
then tells the user that a descriptor parse error "means the node is on
another network … or too old … upgrade the node" (L14578-14590). That
misdiagnoses the failure and leaves every other member in the batch unscanned.
The spec previously said "skip", which avoided this. The build already derives
these members (`export.rs` `member_skips` drops written-form failures only), so
"as built" ratifies the hazard. The spec must say how `export` presents such a
member:
- its own separate call, or
- `addr()`/`raw()` objects, or
- left out of the Core batch, still named, and derived for address lookup only.

Duplicate rows, which stay sane, are unaffected. Then reword the warning so
it promises no more than that.

## Important

**I-1. "As built" is false for `member --for-spend`, and Build impact (2) omits
it.** §4 (L5819) lists `member --for-spend` as a recovery verb, so the new §5a
text makes it derive a row-check-failing member. The build refuses instead:
`member.rs` calls `guard::row_check(ev, s, &[e])?` after the validity check,
and `m11_cross.rs` `m11_cli_rowcheck_fail_skip_named` asserts exit 1 for
`member 0 1 --for-spend`. In the same build, `member 0 0 --for-spend` prints
slot 1's policy warning. Under the new suffix, that run would claim "recovery
still derives it" about the member the verb refuses. The fix has two options:
- carve `member --for-spend` out (one member asked for, so it refuses, as for
  an invalid member), and keep the old wording for it;
- or add `member.rs` and that test to Build impact (2).

The M11 status entry (L2331, "naming and refusing an invalid or
row-check-failing member") states the build's behaviour and now conflicts.

**I-2. The spec does not say which script a derived row-check-failing member
has, and ports could diverge on addresses.** §5a says the written form is the
script "everywhere (… recovery)", and that only "a member whose checked form
passes is then written". A member failing type or sanity therefore has no
written form. The build derives it in its **checked** (unlowered) form
(`eval.rs` ~L915-925: "one whose checked form fails keeps it … reads the
script that release funded"). A member failing only the script limits at E_s
passes `checked_passes`, which runs at minimum values, so it is lowered. The
spec should state both cases, or a port may lower every member or refuse to
derive. The same applies to the per-site lowering rules, which assume a typed
checked form.

**I-3. The spec now contradicts itself on how a checked-form failure is
named.** New §5a text (L6860-6862) says "A checked-form failure found once per
slot is named the same way, by the slot, not an epoch, in a recovery verb's
warning". A few lines earlier (L6767-6768), the warning is "<refusal> …
naming the slot and, for a member, its epoch". The build names the epoch
("slot 1, epoch 0: the row creates timelock mixing …", from `row_check` at 0
and E_s in `guard::recovery_finding`). The build never names a checked-form
failure by slot alone, since `checked_passes` only decides lowering. The
"not an epoch" clause is new in this diff, and Build impact does not mention
it.

## Minor

**M-1. The "invalid member (0, s)" carve-out cannot be reached.** §4 D rule
(L5896) refuses at decode any slot table with an invalid epoch-0 member, so
no recovery verb meets one. §5a (L6771), the status entry (2) and Build
impact (2) still keep the old ending for that case. Either drop it or say
that it covers only the no-path row.

**M-2. The (c) check-order text overreaches, and `address` is not
covered.**
- When epoch E does not exist (past every E_k, or past the index limit), the
  build's `epoch_gone` refusal comes before the written-form check
  (`eval.rs` `member` L729-749). "`--epoch E` past E_s … prints §5a's
  internal-error line" therefore holds only for an E that exists.
- `address` has the same order (`address.rs` L95-97), but the spec states it
  for `member` only.
- The per-member line then says "the written form of the member at epoch
  <E>", naming an invalid member that has no script.

**M-3. The `decode` description is incomplete.** `guard::written_form_notes`
also returns the per-member note (`WrittenFormInvalid`, at epoch 0 or E_s),
and `decode.rs` prints it. `decode` also leaves the refused slot out of its
"deadlines at epoch 0" list. §5a and §7 `decode` mention only the slot line,
and the phrase "which derives no member" sits oddly beside a note that names
one.

**M-4. Earlier status entries are superseded but not marked**, contrary to
the file's "*superseded by …*" convention (e.g. L63, L1048, L1117):
- the PR 41 entry, L3907-3911 ("in recovery's skip list"), which the new
  entry rewords but leaves unmarked;
- the M11 entry, L2330-2332 and L2367-2368, which cites the test
  `m11_cli_rowcheck_fail_skip_named`.

**M-5. Build impact (2) is incomplete.** It is missing:
- the `m5_fold.rs` L49-50 doc comment, which quotes "names the one it
  skipped";
- the doc comments in `guard.rs` (`recovery_finding`: "why a recovery verb
  skips its members") and in `decode.rs` and `member.rs` ("naming the member
  it skips");
- the toolkit manual `45-mr.md`, for the new warning suffix (named only
  under (4));
- the test name `m11_cli_rowcheck_fail_skip_named`, which now misdescribes
  its subject.

**M-6. §6 states the hazard but not its effect.** A member that fails the
mixing rule has a path needing both a height and a time `after()`, which no
transaction satisfies. Its v(S) is then finite but never attainable, so "S
satisfies a signer path" and every wait or spending cost derived from it
(`member --for-spend`'s output, the signer-path tests) overstate what can be
spent. The new sentence names the problem but not what a recovery verb prints
or how it treats v(S) for such a member.

**M-7. `<flag>` is wrong for a `--keys-file` line.** The no-hardened-step
warning now begins "`<flag>` value <n>: key <k>". With <flag> set to
`--keys` for a file line, it reads "`--keys` value <n>". The build names the
position "`--keys-file` line <n>" (`keys.rs` L425 vs `common::nth`), and the
build's warning order is "key `<flag>` value n:". The shell-quoting example is
also moot for a file line, where no shell strips `'`. The rule should cover
the position prefix separately from the example's flag.

## Nit

**N-1. Two added lines are 75 characters, over the 74 that recent status
entries keep.** They are "> attained by no one transaction; (3) §7 `member`:
the slot's written-form" and "> (PR 42), stated once as a rule in §7 beside
the merged-records hint; the".

**N-2. "(a `--keys-file` line included, as before)" (§7 `--keys`): "as
before" has no referent.** Say "as the merged-records hint already did", or
drop it.

## Checked, no finding
- Quote, backtick and parenthesis balance in every added quoted text.
- No gendered pronouns.
- (a) `decode` prints the slot note and keeps its exit code, as built
  (`decode.rs` L26).
- (c) the written-form check comes before `InvalidMember` in `member`, as
  built.
- (4) `--sibling-keys` values go through the same value-merging path as
  `--keys` (`keys.rs` L396-414), so "as values one after another" is valid
  advice for `--sibling-keys`.
- The missing-strings and seed-material texts are still `--keys`-literal in
  the build (`plates.rs` L456, L546), as Build impact (4) says.
- `export` already derives row-check-failing members (`member_skips` drops
  written-form failures only), so (2) is "as built" for `export`, `verify`
  and `decode`, but not for `member --for-spend` (I-1).
