# Whole-diff review: JF fix-list Minors and Nits (r1)

Range: `bbbddf5..5f08fef` (f341f74, dc839be, b182e03, 8ea0ff0, b639442,
14bf594, a164a47, b3a5367, 25d38fb, 5f08fef) and toolkit `64ba5e2`
(`docs/manual/src/40-cli-reference/45-mr.md`). Reviewer: independent
adversarial reviewer, at HEAD 5f08fef.

## Verdict

**NOT GREEN: 0 Critical, 1 Important, 3 Minor, 5 Nit.**

The suite was run once at HEAD with
`cargo test --locked --workspace --no-fail-fast` (nextest is not installed
on this box): **1,867 passed, 0 failed, 30 ignored**. All 39 TRACE rows
(`jfm_*`/`jfn_*`) are present by exact name and pass. No touched file has a
CR. The m14 Core rows were read but not run.

**Environment incident (read first).** The r1-I-1 probe was run as root:
`mr export … --heir-file /dev/null`. The new `write_private` fchmod'ed
`/dev/null` to 0600, and it is now `crw------- root root`. Restoring it with
`chmod 666 /dev/null` was denied to this reviewer by the permission
classifier, so the owner has to decide. Root processes are unaffected;
non-root writers to `/dev/null` fail until it is restored.

## Findings

### r1-I-1 (Important): `--heir-file` chmods whatever the path opens: device files, symlink targets and files of other owners

`crates/mr-cli/src/export.rs:132-154` (`write_private`), called at
`export.rs:674`.

`write_private` opens the path with `truncate(true)` and then calls
`f.set_permissions(0o600)` (fchmod) on the opened file, whatever kind of
file that is.

- **Reproduced as root:** `mr export MR1 --network testnet --seeds … --heir-file /dev/null` exits 0. It prints "heir file written (the `--heir-file` path, replacing the file that was there)" and leaves `/dev/null` at mode 0600 for the whole system. `/dev/stdout` on a tty, or any symlinked target, is chmod'ed the same way.
- **As a non-root user:** fchmod on `/dev/null` (owned by root) fails with EPERM. The run then fails with "cannot write the heir file" after the whole export has printed. Before 8ea0ff0, `std::fs::write` to `/dev/null` worked, so this is a regression.
- **A file owned by someone else but writable by the user (a group-writable shared file):** the file is truncated by the open, the fchmod then fails with EPERM, and the run exits 1. The old content is destroyed and nothing is written.

The review brief asked whether the 0600 write is safe. It is safe for a new
regular file (`mode(0o600)` on create, and umask only narrows), and a
symlink to a regular file is handled as a regular file. It is not safe for
non-regular files or files of other owners.

**Fix:**
- After `open`, call `f.metadata()?.file_type().is_file()`. Fchmod only a regular file the user owns (`MetadataExt::uid() == geteuid`), or treat EPERM from the fchmod as a warning ("could not make the heir file private") instead of a failure.
- Say "replacing the file that was there" only when the target was a regular file.
- Add a test row: `--heir-file` to a FIFO or `/dev/null` leaves its mode unchanged.

The Windows build still compiles: both unix-only blocks, and the `posix`
alias inside them, are under `#[cfg(unix)]`. On other platforms `o` and `f`
are still used mutably, and `Write` is imported unconditionally. The test
`jfm_export_heir_file_private_and_replaced_said` is `#[cfg(unix)]`.

### r1-M-1 (Minor): `check_not_split` calls a mistyped prefix "shell-split groups"

`crates/mr-codec/src/chunked.rs:435-447`, used by `decode_strings`
(`:508`) and `repair_chunks` (`repair.rs:206`).

Any second or later argument that does not begin `mr1` is taken as a group,
whatever its length.

- **Reproduced:** `mr repair MR1 nr1<rest of a full-length string>` exits 2 with "the arguments after `mr1` look like the groups of one mr1 string that the shell split at its spaces". `mr repair nr1…` alone says "string 0: the string does not start with the prefix mr1".
- The case that matters is a chunk set where one chunk's engraved prefix is misread (`mrl…`, `nr1…`). The heir gets a wrong diagnosis and loses the string's index.

**Fix:** refuse `GroupsSplit` only when every later non-`mr1` argument is
short, for example at most the longest group a card is engraved in (the CLI
hint already uses ≤ 12). Otherwise keep the per-string refusal. Add that
case to `jfm_repair_unquoted_groups_named`.

### r1-M-2 (Minor): manual still says every verb refuses an md1 string

Toolkit `docs/manual/src/40-cli-reference/45-mr.md`, the Secrets row of the
conventions table (L36).

The row still reads "seed words …, an ms1 string, an mk1 string or an md1
string is refused by every verb". Since 14bf594 (E51, `units` reads md1),
`units` takes an md1 card and exits 0, which the same chapter's `units`
section now says. The manual mirrors the CLI verbatim, so the two
statements contradict each other.

**Fix:** "… is refused by every verb but `units`, which reads an md1 card
(below)".

### r1-M-3 (Minor): "refused before any line" is not what `export --epochs` does

Errata E51 (`SPEC_ERRATA_mr_v0_1.md`, the "`export` and `member`" bullet:
"a start past the card's last valid epoch is refused before any line") and
the manual (`45-mr.md`, export section: "is refused before any line").

- **Reproduced:** `mr export MR1 --network testnet --seeds … --epochs 9000..9001` prints `card 1: set id …, card digest …` and `rule: @0=seed 1, @1=seed 2` on stdout, then `mr: epoch 9000 does not exist …` (exit 1). With `--card`, an earlier card's members are printed before a later card's refusal.
- The code comment at `export.rs:412` says "before any range is printed", which is true. The row `jfm_export_epochs_clamped_said` only checks `lacks("epochs 20000 … ")`.

**Fix:** reword the errata and the manual to "before the range line", or
move the check ahead of the card loop and pin an empty stdout.

### r1-N-1 (Nit): a plural for a single seat

`crates/mr-cli/src/create/sibling.rs:913-917` prints "this card's seats @1
(typed @0) collide with it too" for a single extra seat. The output is
pinned in `m13a_fold_typed_other_card_seat_unmapped`. E51 claims plurals are
fixed.

**Fix:** "seat @1 … collides".

### r1-N-2 (Nit): doubled parentheses

`crates/mr-codec/src/seating.rs:3013-3016` gives "seats @0 (typed @1)
(letter B) and @1 (typed @0) (letter A)". This is pinned exactly in
`m13a_fold_typed_accept_typed_letter`.

**Fix:** "@0 (typed @1, letter B)".

### r1-N-3 (Nit): angle placeholders left beside the capital-placeholder rule

- `crates/mr-cli/src/create.rs:551` and `:558`: rc-N-3 turned `--round <r>` into `--round R` but left `@j=<r>` / `` `--round @j=<r>` `` in the same sentences.
- `create.rs:1239`: the `upgrade` rewrite prints `` `--word1 @i=<word>` ``, and `jfn_upgrade_word1_at_i` pins the angle form.

E51 "printed placeholders in capitals" says remedy fragments are in
capitals.

**Fix:** `@j=R`, `@i=WORD`.

### r1-N-4 (Nit): `units` on a bad md1 names `upgrade`

`crates/mr-cli/src/units.rs:33` calls `upgrade::read_md1`, whose refusal
reads "not an md1 card `upgrade` can read: …". That is a confusing text
from `mr units`.

**Fix:** map the error for `units`, for example "not an md1 card `mr` can
read".

### r1-N-5 (Nit): one row only checks a constant

`jfm_msg_compromised_member_names_for_spend` (CLI `jf_items.rs:3531`)
asserts on the constant `COMPROMISED_MEMBER` and runs nothing. The golden
`m11_golden__member_hot_compromised_for_spend` does carry the line, so this
is not vacuous overall.

**Fix:** run `member --compromised` without `--for-spend` and assert the
line on stderr.

## Checked and found sound

- **Seat missing (FIXLIST item 1):**
  - The flags remedy, the record that only confirms, and the binding-path reason (`seat.rs:309-329`, also on `verify`) all hold.
  - The other-coin branch rebuilds its own text (`seat.rs:253-266`).
  - The wrong-seed case belongs to E50 and the wrong-network case to E51 item 10, as E51 says.
- **BIP-39 diagnosis (`seeds.rs:512-562`):** the text gives only the count, positions, list names and checksum status. No word is echoed: the row checks every word in the swapped case, and the other cases print only numbers. This fits E47's allowlist.
- **"All at once" refusals still refuse every case they used to:**
  - **12-word seeds:** one error alone keeps `Seed12Word`; any other error is still returned at once.
  - **Typed letters:** a lone letter keeps `LetterTypedUnconfirmed`.
  - **Sibling collisions:** an undecidable path question still refuses when it comes before any certain hit. A later one is skipped only because a certain collision already refuses. `upgrade` keeps one seat per refusal (its remedy differs).
- **`h`-form member descriptors:** `h_form` recomputes the checksum with miniscript's checksum engine over the `h` body, which is Core's algorithm. No `'` is left in the `member` stdout or stderr goldens.
- **m14 Core rows:**
  - `chain_desc`, `normal()` and `core.derive` take any valid checksum.
  - `m14_regtest_liana_deriveaddresses`' `recv.starts_with("tr(tpub")` is unaffected, because the unspendable key has no origin.
  - `kit_consents` exact equality (`m14_regtest.rs:1447`): row "add-wait:4000 keep" is not open (the open test needs an earlier path), so it gets no `--open-slot`. The consents row uses `has_flag`.
  - "0 kit mk1 plates + 2 extra plates" and "2 kit mk1 plates + 0 extra plates" stay plural.
  - No m14 row asserts a changed exit code or text.
- **Spec readings:**
  - The `units` erratum against L8615-8618 ("a value there that is … an ms1, mk1 or md1 string is refused with exit 2") is justified.
  - The missing-tip erratum is justified: L8594-8596's closed list covers only parser errors, and `create`'s tip is not a clap-required argument. The check sits second in §7 "Order of the run", as placed.
  - The epoch-0 `current` erratum against L10312-10316 is justified.
  - The kit-note additions against L9357-9363 are justified.
  - The owner choices cite L6519/L10201 (reminder "every run"), L9444-9449 (a refused run's stdout holds the template and tip lines), "Order of the run" L9416-9434 and L4598-4602 correctly.
  - The anchor ranges match §4 D (L4339-4343).
- **Changed old rows and goldens:** updated for the new text, not weakened.
  - `m12_export_heir`'s prefix match is covered exactly by the new row.
  - The stress golden's 512 + 31 changed lines are the relative-opening suffix and `--open-slot` on exactly the 31 rows its own open verdict lists.
  - The four goldens that lost the Jade line each carry "Jade cannot sign this set's tap leaves" (and, for stress, "cannot register").
- **Capacity refusal:** 1,197 + 1,911 = 3,108, and 3,108 − 2,880 = 228.
- **Relative locks:** `relative_wait` uses 512-s units for `Seconds`, as the rest of the crate does.
- **Bookkeeping:** TRACE's 39 names match the 39 test functions. FOLLOWUPS and the E51 commit list are consistent.
