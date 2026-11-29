# Whole-diff review: journeys fix list items 3, 4, 5 (`export`), r1

**Verdict: RED** (0 Critical, 2 Important, 4 Minor, 3 Nit)

Scope: mnemonic-refugium `872c2af` (RED), `52a1ebf` (GREEN), `0619d31`
(docs: E51 items 3-5, FOLLOWUPS `mr-journeys-items-2-17`, TRACE), and
toolkit `526a83a` (`docs/manual/src/40-cli-reference/45-mr.md`). Inputs:
FIXLIST items 3-5; journey reports J3 (F1, F3), J4 (F8), J6 (F2), J7 (F2,
F11); spec `design/SPEC_refugium_mr1.md` §5c L6290-6302, L6228-6240, §7
L10345-10365, L10450-10462, L10492-10495, L10580-10600, L10828-10875.

Method: I read the diffs, the spec text each change cites, and Bitcoin Core
master `src/rpc/blockchain.cpp` (`scantxoutset`), `src/rpc/util.cpp` and
`src/bitcoin-cli.cpp`. I ran behaviour probes from a throwaway detached
worktree of `0619d31` (`/home/claude/mr-review-wt`, its own target dir;
removed afterwards). The shared checkout was not touched. The probes:

- (P1) OH card, `--seeds <A>` only (seat @1's plate lost), default child
  discovery, `--history`.
- (P2) The same run with `--heir-file`.
- (P3) An OH card whose seat @1 has letter K, with a child entry
  `A/24/0:86:0` whose child letter is K. The correct parent is given.

## What holds

- **The refusal path** (`run`, `export.rs:504-516`): it returns
  `Failure::fail` (exit 1) before any call, footer or heir-file write. The
  `--heir-file` write sits after the check, so a refused run cannot write an
  heir file. The missing-seat lines print only public card fields (letter,
  declared fingerprint, origin path, seat index), which is consistent with
  E47.
- **`call_batches`** (`mr-codec/src/export.rs:130-151`):
  - Its byte count is exactly `call_array`'s output: `[`, the objects
    joined by `", "`, then `]`.
  - That string is exactly the shell argument. Every printed descriptor is
    in h-form (`export.rs:1163`; `mr-codec export.rs:674`), so the
    single-quoted argument holds no `'` and needs no escaping.
  - Batches come out in order, contiguous, never empty, with no object
    dropped or duplicated. The 1,000,000-script bound (`n == per`) is still
    honoured. An object larger than the cap becomes a call of its own.
  - Main, probe and import objects are batched separately over the same
    descriptor list. The heir file's quick calls go through the same
    function over `all_descs`, so for the same descriptors stdout and the
    heir file split identically.
  - The header line's call count and time use the real batch counts.
- **Core semantics** (verified against Core master):
  - `scantxoutset start` "only returns after scan completes".
  - A second `start` while one is running gets `RPC_INVALID_PARAMETER`
    "Scan already in progress, use action \"abort\" or \"status\""
    (`CoinsViewScanReserver`). The spec's `SUCCESS_FALSE` text already
    covers that ("rerun it, and never read it as empty").
  - Each call blocks, so the printed sequence runs one call after another
    when typed or pasted line by line. Scripted runs behave the same.
  - Core has no per-call cap on the number of objects. The per-descriptor
    range limit and the 32 MiB body cap are unchanged.
  - `bitcoin-cli`'s default `-rpcclienttimeout` is 900 s. Smaller calls only
    move further under it.
- **Item 5, the wrong child** (`entry_sources`, `export.rs:1294-1327`):
  - A derived child with another letter is omitted on every card.
  - A child with the right letter but the wrong fingerprint is omitted on a
    card with a Fingerprints TLV. Both J6 F2 cases are covered.
  - On a Fingerprints card with a hot seat, a right child cannot be
    omitted, because its fingerprint is the hot seat's. P3 below is the
    exception.
  - A wrong child can still print only through the letter-only check: a
    cheap-wallet-only entry, or any `--no-fingerprints` card (see N-2), or
    an explicit `--child` declaration, which the spec treats as the heir's
    own statement.
- **Tests**:
  - All nine rows fail on the old build: exit codes, the byte assertions,
    the stub `MAX_CALL_ARG_BYTES = usize::MAX`, and the warning text.
  - The Linux `execve` check in `args_fit` is a real end-to-end check.
  - CRLF is handled (`json_args`, `lines_with`, `calls` all normalise
    `\r\n`).
  - The changed M12 rows keep their reports and change only exit codes.

## Findings

### r1-I-1: `--history` with discovery accounts only still exits 0 and scans nothing

`crates/mr-cli/src/export.rs:504` (empty check) vs `:526`
(`descs.retain(|d| !d.discovery)`).

The emptiness check runs before `--history` drops the discovery accounts.
Probe P1 (`export <OH card> --seeds <A> --history`, seat @1 lost):

- exit 0;
- stdout `descriptors:` with nothing under it, 0 `scantxoutset` lines, 0
  `importdescriptors` lines;
- the history advice and the "a scan that finds nothing is not proof of
  absence" footer still print;
- the only signal is the stderr warning "card 1's members are not scanned:
  …".

This is the exact item 3 symptom (J3 F3, J7 F2: an empty run reported as
success) on the `--history` path, which the spec recommends for every
bundle account and for slot 0 (L10840-10849). No test covers it.

**Fix:** run the "nothing to export" check on the descriptors the stdout
run will actually scan, after the `--history` retain. Discovery accounts
kept only for the heir file do not count. Add a row
(`jf3_export_history_discovery_only_exit_1`). If I-2's refusal is adopted,
it covers this case as well, but the check should still move.

### r1-I-2: a heir missing one plate still gets exit 0 and an heir file that cannot find the vault, whenever seeds are given (the default)

`crates/mr-cli/src/export.rs:517-519`. The implementer's choice is recorded
in E51 item 3, FOLLOWUPS `mr-journeys-items-2-17` and the manual.

Child discovery is on by default whenever `--seeds` is given. So the
journeys' own scenario, "a seed given without its seat's plate" (J3 F3 and
J7 F2 without `--no-child-discovery`), still behaves like this. Probe P2
(`--seeds <A> --heir-file h.txt`):

- exit 0;
- 256 discovery descriptors, 1 main and 1 probe call;
- the heir file is written (536 lines), its scan calls covering only seed
  A's BIP-85 children;
- the finds-nothing footer prints;
- the missing seat appears only as a stderr warning. The heir file carries
  just the pre-existing "seat @1: missing" and "seatings: 1: 0 descriptors"
  lines, buried in its header, and none of the new "what fills it" text.

The heir runs the calls, finds nothing (the vault is not among them), and
concludes the set is empty. That is exactly the failure FIXLIST item 3
targets ("Fix: exit 1, name each missing seat and what fills it, write no
heir file").

**Spec:** the spec does not pin an exit code. It does not support
treating discovery accounts as a substitute for the card's members:

- they "are **never used for seating**" (L10444-10445) and are an extra
  scan for funds no entry names;
- §5c L6299-6300 says a seating with a missing seat "emits no descriptor
  … and reports \"seat 4 missing\"", which concerns the card's members;
- the footer's list of causes (L10828-10836) does not include a missing
  seat, so the footer actively misleads here.

The implementer's reason for not refusing, "the accounts are worth
scanning on their own (a hot-wallet restore from the child's words)",
already has a spec-sanctioned route. An entry target (`--next
0:A/24/0:86:0`, or a discovery account's own `--next` target) narrows the
run, emits no member, and so is never in the `unscanned` list. Refusing
therefore blocks nothing a user wants.

**Recommendation: refuse.** If a card with members > 0 in the chosen
range emits no member for want of a seat, exit 1 with the same
missing-seat lines and "nothing to export for card <c>". Name the entry
and discovery targets as the way to scan the accounts alone, and write no
heir file. If the owner keeps the warning, at minimum:

- print the "card <c>'s members are not scanned: …" lines on stdout and in
  the heir file's header, next to the calls;
- add "a seat was missing (card <c>)" to the finds-nothing causes;
- refuse `--heir-file` for such a run.

Either way, update E51 item 3, the FOLLOWUPS entry and the manual
paragraph (M-1).

### r1-M-1: the manual claims a refusal that does not happen in the default case

Toolkit `docs/manual/src/40-cli-reference/45-mr.md:933-941`.

The paragraph lists "a seed given without its seat's plate" as a run with
"nothing to export" that "is refused, exit 1". With default child
discovery, giving any seed produces discovery accounts, so that run is
*not* refused (P2). Only the following sentence ("A run that still has
bundle or discovery accounts … warns") hints at this, without saying that
`--seeds` alone always brings discovery accounts.

**Fix:** follow the I-2 decision. If the warning stays, say "with
`--no-child-discovery`" for the seed case, and state that a seed given
without its plate otherwise exits 0 with only the discovery accounts.

### r1-M-2: the wrong-child check reads every seat of the child letter, not the hot seat

`crates/mr-cli/src/export.rs:1296-1302`, `:1312`.

`fps` collects the declared fingerprints of every seat whose letter equals
the entry's child letter, and the note always says "the hot seat's".
Probe P3 (no hot seat; seat @1 letter K; entry `A/24/0:86:0` with child
letter K; the true parent A given) omits the **correct** child, with
"has fingerprint affa51ab, not the hot seat's 29f978a5: it is not this
entry's child". On that card there is no hot seat at all.

`create` keeps a child's letter free on its card (spec L165-168, L3221,
L5452), so a conforming `create` card does not reach this today. It is
still a latent false negative that silently hides a hot wallet's restore
lines. It can be reached by a hand-built or third-party card, or by any
future path that admits a child entry whose letter a cold seat shares.

**Fix:** take the fingerprint from the hot seat only: `sc.hot` with
`h.parent == letter && h.child_letter == c.child_letter && h.length ==
c.length && h.index == c.index`, then `sc.fingerprint(h.seat)`. Otherwise
fall back to the letter check. Add a row.

### r1-M-3: the byte cap multiplies the pass count, and so `--exhaustive`'s cost; the seating and discovery estimates do not show it

`crates/mr-cli/src/export.rs:961`, `:1555` (`batch_count` by scripts
only); `mr-codec/src/export.rs:123`.

At 100 kB per call, a main call holds about 75 seven-key objects (E51:
about 1.3 kB each) or about 340 owner-heir objects (about 290 B), not
1,000. Each call is a full UTXO-set pass of about 30 s (spec L10853-10858).
For the spec's `--exhaustive` example (1,215,360 descriptors):

- a 7-key template goes from about 1,216 calls to about 16,200, adding
  roughly 5.6 days of passes on top of the "about 4 days" the spec states;
- owner-heir adds about 20 hours.

The "this run" line counts this correctly. The per-card seating count line
("seatings: N: …, about T") and the discovery line still estimate by
script count, so they understate the cost by days. E51 item 4 notes that
these lines lag, but not by how much, and the spec's "about 4 days" is now
wrong for large templates.

**Fix:**

- compute those two estimates with `call_batches` over the real objects,
  or from a byte-size estimate;
- record the order of magnitude in E51 item 4;
- put `bitcoin-cli -stdin scantxoutset start < callN.json` to the owner as
  an option: Core's `-stdin` reads the extra arguments from stdin, which
  has no `MAX_ARG_STRLEN`. That would restore 1,000 descriptors per call
  and also meet Windows' limit.

### r1-M-4: an empty `unscanned` refusal has no reason when every card has zero members

`crates/mr-cli/src/export.rs:456`, `:504-516`.

`unscanned` is filled only when `members > 0`. If every card's chosen range
holds no valid member, `descs` is empty and the refusal prints only the
generic "nothing to export: …" with no cause. In practice this happens
with member targets only; an un-narrowed `--epochs` range normally has
members.

**Fix:** when `members == 0` for every card, say so ("no member of card
<c> in epochs <lo> … <hi>"). Low priority.

### r1-N-1: one call can still exceed the limit; the doc comment calls this "never seen"

`mr-codec/src/export.rs:125-129`.

An object over 100 kB becomes a call of its own and would still fail
`execve` above 131,071 bytes. With at most 32 seats (about 4.5 kB) this
cannot happen today. A `debug_assert!` or a refusal would make the
invariant explicit.

### r1-N-2: the "choice for the owner" text undersells the letter-only case

E51 item 5 and FOLLOWUPS say only a *cheap-wallet-only* entry is checked by
letter. Any `--no-fingerprints` card with a hot seat is also letter-only:
`m12_export_kind2_derivation` now pins a stranger's same-letter child being
printed. Mention both.

### r1-N-3: duplicate and narrower stderr text for the J6 F2 case

When the parent's child has another letter, stderr now carries two
warnings: the seating's "… seed <n> is not this card's parent, or its
passphrase is wrong" and the new note. The new note names only the
passphrase cause; it drops "not this card's parent". Consider adding "or
seed <n> is not this card's parent" to the note.

## Not findings (checked)

- Exit codes: every refusal is `Failure::fail` (exit 1); no usage-error
  code was misused.
- No seed words or passphrases appear in any new text: the seed position,
  letter, fingerprint and path are all public under E47's allowlist.
- The stdout and heir-file quick calls batch the same descriptors the
  same way. Under `--history`, stdout shows no quick calls by design.
- `jf4_*` rows exercise the real CLI output through `execve` on Linux. Not
  vacuous.
