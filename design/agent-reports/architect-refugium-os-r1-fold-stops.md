# Architect: exact texts for the refugium-os note r1 fold STOPs

Agent: Claude Opus 5.5 (claude-opus-5-5), architect (analyst). Brief: coordinator
`briefs/architect-refugium-os-r1-fold-stops.md`. Worktree `/scratch/cache/wt-mr-refugium-os`, head
1781408f (note unchanged since fold 45cf8cd1). Spec cited as `design/SPEC_refugium_mr1.md@1781408f`
(byte-identical to 4e927cc7: `git diff --stat 4e927cc7 1781408f` lists no spec change).
Fix texts: `design/agent-reports/fixtexts-refugium-os-r1-stops.txt` (11 fixes, all in
`design/DESIGN_refugium_os.md`).

No STOP remains: every work-list item has a text, and none needed a product choice beyond B35-B39.

## Proof the file applies

Scratch worktree `/scratch/cache/wt-mr-os-arch-scratch` at 1781408f (the brief's
`git worktree add --no-track --detach` fails, "--[no-]track can only be used if a new branch is
created"; ran without `--no-track`; papercut logged). Applied the 11 fixes with a scratch script
(each anchor asserted count 1 in BASE, old containing anchor, no overlap), committed, ran
`fold-check.sh /scratch/cache/wt-mr-os-arch-scratch 1781408f <fixtexts>`:

```
fold-check: gate ok (/scratch/cache/fold-check.RCWHcH/gate.txt)
fold-check: PASS (11 fixes, 1 files changed, 1 commands)
fold-check exit 0
```

Negative control: one appended line committed on top -> `fold-check: FAIL extra-hunk`, exit 1.
Scratch worktree removed (`git worktree list` no longer shows it). `allow: design/agent-reports/*`
is declared so the controller's report commits on the branch are not extra files.

## Per item

1. **I-1, `hot-seat @<j>` description (§2.11).** Replaces the `hot <letter>` bullet with itself plus
   "A `hot` line requires the three lines below" and one bullet each for `hot-seat`, `hot-floor`,
   `hot-taken` (items 1 and 2b share this one fix). `hot-seat` = the seat `create --hot @j` takes,
   computed by mr-gui, copied into I2 (matches the settled §2.12 bullet).

2. **I-2.** (a) The order lives in §2.8 "Order of the session" (§2.7 has no order list; confirmed by
   reading L331-349 and L350-369). The review's sentence goes in a parenthesis after "make every
   key", verbatim, plus "`: hot-taken` plus the letters read, §2.11" to tie `taken` (the codec
   parameter) to the I1 line. (b) Checked against code and spec:
   - `hot::hot_child_search` (`crates/mr-codec/src/hot.rs:256-264`) = `history::floors(...).floor`
     then `history::search_above` (`history.rs:666-694`): start at floor+1 (0 when `None`), up to 15,
     skip the parent's own letter and `taken`. So the I1 floor feeds `search_above` directly; the text
     says so.
   - The floor (`history.rs:559-563`; spec@1781408f:L18543-18561) is the highest child-entry index of
     any not-disproved given card naming the parent, at either length, plus every `--retire-child`;
     unconfirmed cards raise it too (spec L18557-18559). `--first-hot-child` gives an empty floor
     "apart from unconfirmed cards" (spec L18684-18687), so the review's mapping
     "`--first-hot-child` -> `none`" is not exact; the text defines `none` as "no input names one".
   - Disproof (`history::confirm`, `history.rs:466-496`) needs seed L, which mr-gui never has. My
     decision: mr-gui counts every card naming the parent. Its floor is then >= `create`'s (a superset
     of inputs), so mr-sitting's index always passes `create`'s check (i) (spec L19495-19500); the
     cost is skipped indexes only when a card would be disproved (a wrongly given card). Rejected:
     I1 carrying the history cards' child entries so mr-sitting confirms them (larger I1 grammar for
     the rare mis-given-card case).
   - Taken (`app/create/hotrun.rs:424-450`; spec L18505-18515): cold seat letters, lettered bundle
     entries without a child, and on a successor every letter a given card names (`chain_taken`,
     spec L21405-21406). The parent's own letter is excluded by `search_above`, so it is not listed.

3. **I-4.** (a) B39 sentence: new paragraph at the end of §2.13 (where plate labels are), including
   that the spec makes the plain label replace the default and requires `--root -` (spec
   L15196-15199), so B39 is an erratum; a matching §4 line is added (one fix beyond the literal work
   list; drop it if unwanted, and then also drop "an erratum (§4)" from the B39 paragraph). "by
   mr-gui" is my inference: after `create` the session and I3 are wiped (§2.7) and `create` runs from
   mr-gui (§2.10), so mr-gui is the only actor left; the label holds no secret. (b) Consumer sentence
   replaced: W6 engraves what the `label` line names, default root label for `label default`, the
   letter for `label <L>`. (c) Decision: the Root cell keeps "(spec L15173-15174, verbatim)"
   unchanged; the label text is quoted once, in §2.13, where W6 consumes `label default` (checked
   verbatim against spec L15173-15174). Rejected: quoting it in the table cell too (two copies to
   drift).

4. **I-5.** New paragraph after the parity paragraph (after "`grep -c` at 4e927cc7.", before the
   "Exception to byte parity" paragraph), so the parity sentence stays whole. Words changed: "Both
   binaries run" -> "In the parity suite both binaries run" (the paragraph now follows the caller
   check, so "both binaries" needed its subject); the command sits on its own line so the inline code
   is not wrapped. Rest verbatim. Re-ran the review's evidence here: `unshare -rn ls /sys/class/net`
   -> 8 entries; `unshare -rnm sh -c 'mount -t sysfs sysfs /sys && ls /sys/class/net'` -> `lo`, exit 0.

5. **Rulings record.** The note records rulings in its header Status line (L2-4, "draft 2 folds
   Brian's rulings B28-B34") and the citation key (L9, "B1-B34"). Two fixes: a sentence after the
   Status line listing B35-B39 with where each lands, and L9 "B1-B34" -> "B1-B39". This absorbs N-1's
   header point (same line, L9). N-1's other half (§1.5 L115, §2.9 L374, §3 O4 still saying
   "[O4]"/open) is not edited: it stays filed as `os-note-r1-n1`, and the Status sentence says so and
   gives B36's values.

6. **§3 O3.** "(I2 carries no flag, for deniability)" -> "(I2 carries no such flag for a key, for
   deniability, except the hot parent's `hot-parent-passphrase`, which `create` and the kit notes
   need, B37, §2.12)".

7. **§2.3 synopsis.** Inserted after the `child` entry: "`mr-sitting verify --plan <file>
   --hand-back <file>`: the §2.8 verify step alone, for a plate the hand-back marks `verified no`;
   writes nothing (B38)." Same `<file>` style as `sit`.

8. **§2.6 period.** Restored, and "(above)" -> "(§2.12)": the bullet lives in §2.6, and the
   `hot-parent-passphrase` text it points to is in §2.12, below it. This is a word change beyond the
   period; revert to "(above)." if the controller wants the period only.

## Observations (not on the work list; no text given)

- Minor: I1's example (§2.11) and I2's example (§2.12) now hold placeholder lines (`hot-seat
  @<j>`, `hot-floor <none|0..15>`, `hot-taken <L,…>`) inside an otherwise concrete signet example,
  and I2's example lacks `hot-seat` and `hot-parent-passphrase` lines. Fill with example values
  (e.g. `hot-seat @5`, `hot-floor none`, `hot-taken B,C,D`) at the next fold.
- Open question for the spec author (not a STOP here): `create` allows a hot child with no hot seat
  (a cheap-wallet-only child, `--hot` absent; spec L19324-19325, `history.rs` `HotRequest.hot_seat`).
  The note's `hot` block always has a hot seat (`hot-seat` required, a `hot-path` for the seat).
  Whether plans may express a seatless hot child is a product point if anyone wants it.
- For the spec author: `hot-floor 15` leaves no index; `search_above` then fails
  `HotChildExhaustedAll`. Whether mr-gui refuses to export such a plan is not stated.
- For the spec author: the record route makes `create` defer some checks to a "closing sitting with
  seed L" (spec L19300-19301, L19689-19691); mr-sitting holds seed L in the session and could run
  them, but the note does not say who does.

## Essential files

- `/scratch/cache/wt-mr-refugium-os/design/DESIGN_refugium_os.md`: L1-15, L218-228, L314-330,
  L350-369, L486-493, L540-561, L562-592, L613-646
- `/scratch/cache/wt-mr-refugium-os/design/agent-reports/fixtexts-refugium-os-r1-stops.txt`: all
- `/scratch/cache/wt-mr-refugium-os/design/SPEC_refugium_mr1.md`: L18500-18561, L18678-18684,
  L19306-19326, L19488-19500, L15165-15215
- `/scratch/cache/wt-mr-refugium-os/crates/mr-codec/src/history.rs`: L466-496, L559-575, L599-694
- `/scratch/cache/wt-mr-refugium-os/crates/mr-codec/src/app/create/hotrun.rs`: L424-450

Counts: 0 STOP; 8 work items, 11 fixes (1 beyond the list: §4 erratum line); 1 Minor, 3 open
questions for the spec author; fold-check PASS (exit 0).
