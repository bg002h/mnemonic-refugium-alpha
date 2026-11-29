# REVIEW-mr1-r66 — re-check of the r65 fold (E47, uncommitted)

Scope: the current `git diff` of `design/SPEC_refugium_mr1.md` against
master `96f7e8a`, compared hunk by hunk with the diff r65 reviewed; the
"r65 fold" section of `design/agent-reports/FOLD-e47.md`; build
`origin/claude/project-thread-o0042a` at `23b6c35`. Line numbers are
the working tree's.

**Counts: 0 Critical, 1 Important, 3 Minor, 3 Nit.**

## Checked and found right

- **I-2** (§6 L7657 ff.): "(*default*, E47; this replaces the consent
  condition above for `create`'s own check)" removes the contradiction
  between neighbouring sentences. It is scoped to `create`, so
  `upgrade` keeps the old rule. Status item (i), Build impact (7) ("the
  spec text changed") and "(one, (i), changes what it refuses)" say
  the same. It agrees with `create/policy.rs` (`deadline_verdict(…,
  true)` on every row; the bit set only for a marked row found open
  with `--open-slot`).
- **m-1** (§4): "anything between backticks … or a template fragment"
  now matches `Numbering::line`.
- **m-2**: one line naming every such card matches
  `crosscard_impossible` (`names.join(", ")`, `md1 <8 hex>`).
- **m-3**: `CardString` checks only the prefix, so the value is a clap
  error (exit 2). A non-decoding `mr1`/md1 value fails in
  `sibling.rs` with `Failure::fail` (exit 1). The fold matches both.
- **m-4, m-5, m-7, m-8, n-1 … n-5**: each is applied as proposed and
  matches the build (`label_secret` counts `name.chars()` for 40 and
  skips combining marks only in the token limit; `create.rs:1282`
  warns only without `--no-fingerprints`). The m-7 text now puts the
  device name before the report, with exit 1 and a rerun.
- **m-9 decision**: an address or descriptor typed to `upgrade` is
  named by its flag. This follows from the ruling's "everything else is
  named by its flag and position", and no spec text quotes one: `mr
  upgrade`'s "`--funded-address <addr> --index I`" is a literal
  placeholder, and the witness refusal prints computed seatings.
  Nothing in the build quotes one either (`upgrade` is M13b).
- **Removed lines**: the diff has 24 '-' lines. The 22 from r65 are
  unchanged in kind. There are two new pairs:
  - L251-252 (the device-name clause) is reworded with every fact
    kept.
  - L300-301 (the per-group advice) is now conditional; see m-2 below.
  - m-8's "end by printing the set id and" is replaced as intended.
  - No test vector is lost.
- **Line length**: no new line is over 83 columns.

## Critical

None.

## Important

### I-1 (r66): the per-seed prompt sentence gives the prompt a trigger the spec never set, and the refusal after it then refuses every piped run

L6921-6937. The r65 fix inserts: "(besides §5c's prompt per seed, r19
M3, which asks each given seed's passphrase **when `--passphrase`
does not give it**, … read as the second passphrase is: echo off,
**compared nowhere**, never printed; a build gap, E45)". Then, a few
lines later, unchanged: "No answer to **the passphrase** or the name,
or an empty name, is refused (exit 1)", and "The typed passphrase is
compared by re-deriving the parent with it".

- **An invented trigger.** §5c L5793 (r19 M3) says only "`--passphrase
  <n>=…` for the n-th seed given (from 1), or a prompt per seed". It
  does not say when the prompt fires, or what an empty line or end of
  input means. The build has no prompt (`mr-m11-passphrase-prompt`,
  open), so there is no build reading to adopt. "When `--passphrase`
  does not give it" makes every seed with no passphrase prompt on
  every run.
- **An ambiguous refusal.** Read with that trigger, "no answer to the
  passphrase … is refused" covers the per-seed prompt too. Every
  `create` given seeds on a pipe or file with no `--passphrase` would
  then exit 1. An empty line, the only answer meaning "no passphrase",
  is left undefined.
- **Two readings of one word.** "Compared nowhere" beside "the typed
  passphrase is compared" gives "passphrase" two readings in one
  paragraph.

The r65 proposal (my wording) invited this. The fix should record the
prompt's place without inventing its semantics.

Fix: replace the parenthesis with "(besides §5c's prompt per seed, r19
M3, a build gap, E45: its trigger and answers are §5c's, not fixed
here; it is asked with the seeds, before every question below, and read
with the echo off as below, never printed)". Change "No answer to the
passphrase or the name" to "No answer to the second passphrase or the
name". Change "The typed passphrase is compared" to "The second
passphrase is compared". Status (k) needs no change.

## Minor

### m-1 (r66): fold decisions sit unmarked inside the paragraph headed "owner ruling", and the status block does not record the m-9 decision

L8174-8196. The §7 paragraph is headed "(**owner ruling, Brian
2026-09-30 04:19**, E47)". It now carries two r65 additions:
- "a seed letter A … P, a BIP-85 child `<L>/<len>/<i>` and a bundle
  entry, printed from their parse";
- "a `--funded-address` or `--witness-descriptor` value, which the list
  does not admit, is named by its flag".

Both are the fold's derivations. The status block's owner-ruling entry
lists neither. A reader cannot tell the owner's words from the spec
thread's defaults. The status E47 entry does not mention the address
and descriptor decision, which is a spec decision about `upgrade`, not
a build reading.

Fix: tag both additions "(*default*, r65 m-9, under the ruling)". In
status item (d) append: "the typed list adds seed letters, children and
bundle entries, and `upgrade`'s `--funded-address` and
`--witness-descriptor` values are named by their flag (r65 m-9)".

### m-2 (r66): the seed-count change drops the per-group advice for runs without `--hot-child`, and the status does not say so

'-' L300-301. The old sentence printed §3's per-group advice "when the
seeds the heir must give `export` together exceed 16". Its scope was
unclear, but it could apply to any run. Now the advice appears only
with `--hot-child`, matching `seed_count_lines`. With distinct letters
and no hot child the count is at most 16, and `held` has its own
advice (§7 L8659). The case lost is a run whose seeds share letters (a
reused-letter bundle seed beside a seat's seed, which the build only
warns about). This is a narrowing to the build's reading, from my r65
m-6. It is not recorded as one.

Fix: in status item (n) append "and §3's per-group advice, formerly
unscoped, is printed with the count, so only with `--hot-child` (a run
without it that reuses a letter gets no advice; `held`'s own advice
stands)". Alternatively, keep the advice unconditional in §5c and list
the non-hot case as a build difference in Build impact (11).

### m-3 (r66): "§9 Q35's refusal of a mainnet card" names a refusal the spec does not have

L8893. §9 Q35 (L10923) says only that "no mainnet card may be
engraved" until Pr is numbered. No verb is told to refuse, and §3's
vectors compute mainnet cards. The refusal is the build's plan D7
(`network.check_mint_allowed()`). My r65 n-6 suggested this wording,
and it over-claims: a port reading it would add a mainnet refusal to
`create` as spec.

Fix: drop the parenthesis from the spec, and keep in FOLD-e47 "Not
folded": "the build refuses mainnet minting first (plan D7, while Pr is
unregistered, §9 Q35); the spec states no such refusal". If the spec
thread wants the refusal, add it as a separate *default* rule under §9
Q35, not inside an ordering sentence.

## Nit

### n-1 (r66): the typed list has no 8-hex set-id prefix

L8174 ff. The bounds bullet admits `--compromised`/`--hot-on` "8 or
16" digits, and the build quotes an 8-hex prefix
(`sibling.rs:438`, "`` `{flag} {t}`: two given cards have this 32-bit
prefix ``"). The typed list has "a 16-hex-digit set id" and "an
8-hex-digit fingerprint" but no set-id prefix. Fix: "a 16-hex-digit set
id or card digest, or a set id's 8-hex-digit prefix (`--compromised`,
`--hot-on`)".

### n-2 (r66): "below" twice in §7's usage-error sentence

L8163-8165: "… a typed value the allowlist below lets `mr` quote (…), as
the allowlist below requires". Fix: drop the second "below", or end at
"(a bare integer as above, a flag name)".

### n-3 (r66): §6 gives `upgrade` a closing checklist defined for `create`

L7772: "`create` and `upgrade` print the set id and end with a closing
checklist (§7 "The closing checklist")". §7 defines that checklist
under `create`, with `create`-only lines (hot device check). Fix: "(§7
"The closing checklist" for `create`; `upgrade`'s holds the same lines
that apply to it)", or leave `upgrade`'s order to M13b.
