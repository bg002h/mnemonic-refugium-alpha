# Whole-diff review r1: journeys fix-list items 2, 6, 13, 14 (`create`)

**Verdict: RED** (0 Critical, 1 Important, 2 Minor, 4 Nit)

Scope: mnemonic-refugium `ab17db7` (RED), `8fe9cb0` (GREEN), `cd7392c`
(docs: E51, FOLLOWUPS, TRACE); mnemonic-toolkit `46d7026` (`45-mr.md`).
Inputs: FIXLIST items 2, 6, 13, 14; reports J1, J2, J3, J4, J6; spec
`design/SPEC_refugium_mr1.md` (normative). Coordinator input: CI's
regtest job is red on `cd7392c` at `m14_regtest_hot_lost_step3_new_set`.

Method: I read the whole diff and the spec lines each change cites. I
built `mr` (dev profile, opt-level 2) in a detached worktree of
`cd7392c` under `/home/claude/wt/`. I ran the changed suites: `jf_items`
17/17, `m13a_create_core` 54/54, `m13a_create_kits` 18/18,
`m13a_fold_review` 20/20, `m13a_fold_r5` 21/21 and `m10b_history`
15/15, all passing. I then ran throwaway probes (a scratch test file in
the worktree, never committed) on these cases:
- the hot seat, a helper, a seat in several kits, `--no-fingerprints`, the 3of5 and owner-heir(-tr) presets and a creator holding every seed;
- a Liana-shaped `or_d(multi, and_v(thresh(1,…), older))`, `thresh` with an `older` child, `multi_a` under `tr()`, and `and_v` of two multis;
- the 4,096 cap;
- `--same-seed` in the typed and the stored numbering;
- `--compromised` given as `--sibling`, as `--bundle-card`, as both, and by its 8-digit prefix;
- the `--keys` refusals on a swapped template with `--round`.

The worktree and its target were removed afterwards.

## Verified (no finding)

- **Item 2.** Every kit mk1 plate gets one `mk encode` line, naming its
  kits. I checked the hot seat (it carries the derived child key and the
  child fingerprint, which match the role table), helper kits,
  multi-kit seats, every preset tried, and `--no-fingerprints`, which
  prints `--privacy-preserving`. The flags match `mk encode`'s
  documented CLI (`44-mk-cli.md`: `--xpub`, `--origin-fingerprint` |
  `--privacy-preserving`, which are mutually exclusive,
  `--origin-path`, `--policy-id-stub`). The extras' lines are unchanged.
  No secret material reaches stdout: xpubs, fingerprints, paths and the
  stub are all public, and the child words stay on stderr as before.
  Seats print through `nb.seat` (E47 typed column).
- **Item 13.** I checked `member_key_sets` and `quorum_text` on these cases, and each came out correct:

  | Template | Role table prints |
  |---|---|
  | `thresh` / `multi` | `2 of @0, @1, @2`, `3 of @0 … @4` |
  | mandatory key beside a quorum | `@0 + 1 of @1, @2` |
  | `thresh` with an `older` child | `with @1; 1 of @0, @1 after older(…)` |
  | Liana recovery `thresh(1,…)` | `1 of @3, @4 after older(52560)` |
  | `and_v(multi(1,…),multi(1,…))` | `one of @0 + @2 or …` |
  | `multi_a` under `tr()` | correct |
  | the decaying template's 2-of-2 | still `with @1` |

  The uniform-threshold test in `quorum_text` is sound: distinct sets
  that all contain `mand`, one per (k−|mand|)-subset of `opt`.
  `--same-seed` flags 2-of-3 and 3-of-5 groups, and does not flag 2 of 5
  or single-key heir paths. Its warning gets the typed column through
  `map_warnings`.
- **Item 14.** The reading holds. The synopsis L8779-8780 lists
  `--keys @j=… …` unbracketed beside `[--seeds …]`. L8801-8803: "`--keys`
  need not bind the hot seat, whose key `create` derives from the hot
  child" (the only derived key). §5c L5506-5508: "With `--seeds`, each
  seat takes the letter of the seed that derives its key at its origin
  path". L5581-5586: the `verify --seeds … --keys` check "derives each
  seat's key from the seed of its letter and compares it with the record
  or plate for that seat … A letter check alone (`--seeds` without
  `--keys`) passes on a swapped map". So `--keys` stays mandatory.

  Both numberings name the right paths. On
  `wsh(or_d(pk(@1),and_v(v:pkh(@0),…)))` with `--round @0=1`, `create`
  prints "typed @0 at m/499'/1'/33', typed @1 at m/499'/1'/0'". The
  single-seat text, "typed @0 (stored @1) … the xpub at m/499'/1'/33'",
  is also correct.
- **The r5 snapshots.** I diffed all ten regenerated snapshots. The only
  changes are the 3of5 role-table rows ("with …" became "3 of @0 … @4")
  and the closing `--keys` line. Nothing unintended is hidden.
- **Other checks.**
  - No CRLF in any changed file.
  - The RED rows are not vacuous: `jf6` checks the decoded header and finds no `Card` entry, and `jf2` checks exact lines.
  - The manual chapter matches the build, apart from the item-6 paragraph (r1-I-1).

## Findings

### r1-I-1 (Important): item 6 drops a `--bundle-card` the spec says is listed, and breaks the Core row `m14_regtest_hot_lost_step3_new_set` (CI regtest red)

**Where:**
- `crates/mr-cli/src/create.rs:1326-1352` (`compromised_early`, `unlisted`) and `:2175-2179` (the warning);
- `crates/mr-codec/src/error.rs:399-404`;
- `crates/mr-cli/tests/m14_regtest.rs:2438-2453`, the control: "given as `--bundle-card`, a compromised card is listed for good", which asserts `also.contains(bundle_name(id))`.

The same change is recorded in E51 item 6, in the manual `45-mr.md`
L692-698, and in the TRACE row `jf6_create_compromised_bundle_card_not_listed`.

**Spec.** Which one is right: the M14 control.

- §5c L6957-6958: "The card must also be given as `--sibling` or `--bundle-card`; `create` refuses the flag otherwise".
- §5c L7000-7003, inside the paragraph on a card given as `--sibling` on other paths, where `create` "prints, in place of the order of a move, … or, for a card given with `--compromised`, 'set <id> is compromised: move every funded member by §7a (deadline: its hot path's opening)'; **`--bundle-card` also lists it on the new card (§3)**."
- §7a step (3) L11136-11139: "giving every compromised card with `--compromised <id>` (each also as `--sibling`, not `--bundle-card`, **which would list a compromised card on the new card's bundle for good**, §3, r30 N-7; they are kept, labelled, in every kit)".

§7a is advice to the person running `create`. The consequence it warns
of ("would list … for good") presupposes the behaviour L7003 states
outright: `--bundle-card` lists the card. No spec line lets `create`
leave out an entry the user explicitly asked for, or refuse one. The
M14 control pins exactly the spec-literal reading.

The GREEN instead overrides L7003 under an erratum the build wrote for
itself ("§7a's rule wins over L7003's listing"). E51's "choice for the
owner" offers only "refuse" or "drop with a warning", never "list it,
as the spec says". The GREEN gates ran `cargo test --workspace`, which
skips the `#[ignore]`d Core rows, so the contradicting control was not
seen. A grep of the ignored rows for the old behaviour would have found
it.

**What J6 F4 got right under the spec:**
- The old refusal text ("give set {0} as `--sibling` or `--bundle-card` too") steered the user into the listing §7a warns against. That text is the build's (*default*, E44), so the new text is a legitimate fix.
- The sweep line is spec-attached to the `--sibling` print, and the spec is silent for a `--bundle-card`. Printing it is an additive reading, harmless and worth keeping, but record it as such in E51.

The new refusal text says `--bundle-card` "would list it on this card's
bundle for good", yet this build no longer lists it. The tool now
contradicts itself.

**Failure scenario:**
- CI `regtest` is red on `cd7392c`.
- A user who passes `--bundle-card S1 --compromised S1` on purpose, for example to keep S1 named on the new card for the heir's scan, gets a card without the entry. The spec says that entry is there, and a card's bundle can never change afterwards (§3).

**Suggested fix.** Either:
- (a) **Spec-conformant now.** Revert the suppression: list the card as L7003 says. Replace the warning with "set <id> is compromised and is listed on this card's bundle for good (§3); §7a step (3) gives a compromised card as `--sibling`, not `--bundle-card`". Keep the new `CompromisedCardNotGiven` text and the sweep line. Update the `jf6_create_compromised_bundle_card_not_listed` row, E51 item 6 ("listing kept per L7003; the owner may rule for refusal or omission"), the TRACE row and manual L692-698. Or:
- (b) **Get the owner's ruling first.** It must amend §5c L7003. Then update the M14 row's control to the ruled behaviour, in lockstep.

Either way, the GREEN must not ship a normative deviation that leaves a Core row red. Until the owner rules, (a) is the default.

### r1-M-1 (Minor): past the cap, the role table falls back to the "with" form, the exact defect item 13 fixes, and the `--same-seed` quorum check goes silent

**Where:**
- `crates/mr-codec/src/paths.rs` `member_key_sets` (`member_leaf_paths` TooManyPaths → `None` for every path) and `key_sets` (`binomial(...)·partial.len() > MAX_KEY_SETS → None`);
- `crates/mr-cli/src/create.rs` `role_table` (the `quorum` is `None` → "with …" branch) and `same_seed_quorum` (`let Some(sets) = sets else { continue }`).

**Failure scenario.** Probed: `wsh(multi(8,@0,…,@15))`, a legal
16-seat template whose C(16,8) is 12,870 sets. The role table prints
"@0 …: with @1 + @2 + … + @15", which says every key signs, for an
8-of-16. The same happens for any template whose subset enumeration
exceeds `MAX_PATHS` anywhere: every path falls back. Under
`--same-seed`, a seed filling 8 of those 16 seats spends alone and is
not flagged. E51 records "past 4,096 sets a path keeps the old form",
but the old form is a false statement, not merely a less precise one.

**Suggested fix.** In the fallback, never print "with"; print a form
that claims nothing false. For a path whose only leaf is a single
`multi`/`thresh`, compute "k of …" from the tree node directly (no
enumeration). Otherwise print "a quorum over @0, …, @15 (too many
signing sets to list)". For `same_seed_quorum`, test each
`multi`/`thresh` node from the counting tree (`member_count`/`Count`):
flag when |group ∩ node's keys| ≥ k. Add a row for 8-of-16.

### r1-M-2 (Minor): the new codec logic has no unit tests, and some CLI rows under-test their claims

**Where:** `crates/mr-codec/src/paths.rs` (`member_key_sets`,
`key_sets`, `quorum_text`, `binomial`, `combinations`) has no test in
`mr-codec`. `crates/mr-cli/tests/jf_items.rs` `jf13_create_role_table_threshold`
is commented "A key every set needs keeps 'with'", but it asserts only
`ends_with(": alone")`.

**Gaps:**
- No test covers the "one of … or …" form, a Liana nest, the cap or `None` path, or `binomial` saturation.
- No test covers a kit-plate line under typed≠stored numbering ("seat @0 (typed @1)").
- No test covers the non-uniform case where `mand` is non-empty but the sets are not all k-subsets.

A later refactor of the walker (for example the `collapse` grouping, or
the `key_path` / `leaves ⊆` filter in `key_sets`) can silently change
role-table text that is only pinned for 2-of-3 and 3-of-5.

**Suggested fix.** Add codec unit tests for `quorum_text` and
`member_key_sets` on these templates:
- `and_v(v:multi(1,@0,@1),multi(1,@2,@3))`;
- `or_d(multi(2,@0,@1,@2),and_v(v:thresh(1,pkh(@3),a:pkh(@4)),older(N)))`;
- `thresh(2,pk(@0),s:pk(@1),sln:older(N))`;
- `thresh(2,pk(@0),s:or_i(…),s:pk(@3))`;
- a multi over the cap.

Also add one CLI row with a swapped template asserting the kit-plate
line's typed column, and either assert "with" on a 2-of-2 or reword the
jf13 comment.

### r1-N-1 (Nit): the `--keys` refusal always mentions `--seeds`

`crates/mr-cli/src/create.rs` `seat_keys` (the first refusal). "`--seeds`
checks the keys' letters but supplies no key (§5c)" prints even when no
`--seeds` was given. Say it only when `--seeds` is present.

### r1-N-2 (Nit): the closing `--keys` line overstates what refuses records

`crates/mr-cli/src/create.rs` `role_table` (the "from now on …" line).
The line says `member` and `address` take "each seat's mk1 plate or
seed, not these records". §2 L3339-3343 and §7 L8509-8512 say `member`
and `address` take a record as the **confirmation** of a seat a seed
supplies, and that `upgrade` (besides `verify`) takes records as keys.
Suggest: "… for `mr verify` (`member`, `address` and `export` take each
seat's key from its mk1 plate or seed; a record only confirms a seed
there)". Update the manual sentence to match.

### r1-N-3 (Nit): `same_seed_quorum` details

`crates/mr-cli/src/create.rs` `same_seed_quorum`:

- **Groups are not transitive.** Each group compares only against its first seat. With mixed known and unknown fingerprints, `hot::same_seed` is not transitive: a and b share a letter, a and c have different fingerprints, b and c share a letter. Seat c then misses b's group.
- **It checks member (0, 0) only.** A quorum path that slot 0 turns `off` but a later slot keeps is not flagged.
- **The "one of" text has no length bound.** It can list up to 4,096 alternatives on every seat's row.

Suggested fixes: use union-find grouping, run the check per slot at
epoch 0, and truncate long "one of" lists.

### r1-N-4 (Nit, probably pre-existing): a compromised card given twice prints its retired child twice

With `--sibling S1 --bundle-card S1 --compromised S1`, `create` prints
"children of seed A retired by this create's inputs: A/24/0 (the hot
child of compromised set …), A/24/0 (the hot child of compromised set
…)". Dedupe by (letter, len, index). This is not introduced by this
diff as far as I can tell (the history inputs are per given flag), but
item 6 now makes this combination a documented path.
