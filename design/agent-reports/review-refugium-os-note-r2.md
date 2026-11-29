**⚠ r2: 0C/3I/7M/1N**
Claude Sonnet 5.5 (claude-sonnet-5-5), agent type reviewer. Round r2 of `design/DESIGN_refugium_os.md`
(head 5d1366bf, note last changed 93d13f20). Read-only; nothing committed.

Fold accounting (no transcription error found; every defect is in the text the fold was given):
fold-1 (Haiku 5.5 transcribing Opus r1 texts, 45cf8cd1): 2 I, 4 M. fold-2 (Haiku 5.5 transcribing Opus
architect texts, 93d13f20): 1 I, 2 M, 1 N. pre: 1 M.

## r1 Importants, one line each
- I-1 (hot block cannot drive `create`): fixed. Note L563 gives `hot <L> <len> <i> <word 1>`, `hot-key`, `hot-seat @<j>`, `hot-parent-passphrase`; L502 adds `hot-seat` to I1. Matches spec L19306-19326 and the record route (`hotrun.rs` plan_from_record).
- I-2 (wrong search, no floor): fixed except the successor case (M-1). L47 and L504-518 match `hot::hot_child_search` (= `history::floors` then `search_above`, hot.rs:256-264, history.rs:666-694). Tried children are optional in the record route (spec L19664-19700: `check_tried` refuses wrong ones, requires none), so skipped indexes need no I2 line. Record-route floor counts every given card, no disproof (`floors_record`, history.rs:1185), so mr-gui's floor equals `create`'s exactly.
- I-3 (`letters none` false PASS): fixed (L373 text, L559). Residual M-2.
- I-4 (root label): label fixed (L42, I3 `label default`, W6 sentence). The B39 set-id offer is not implementable as written: I-3 below.
- I-5 (parity vs network test): fixed. Ran the printed form: `unshare -rnm sh -c 'mount -t sysfs sysfs /sys && exec ls /sys/class/net'` printed `lo`, rc 0; same form with `exec mr --version` printed `mr 0.1.0-alpha.1 (4e927cc7)`; with `mr root --network signet --letters B --from coins` ran; bare `unshare -rn ls /sys/class/net | wc -l` gave 8.
- I-6 (verify later): partly fixed. The command exists but is underspecified: I-1 and I-2 below.
- I-7 (parity vs B29 line): fixed. Ran `mr child --network signet --letters B`: the line `these words carry no passphrase: load them with none, and export their keys with none` is on stderr, last of the words print, before the wipe line; the exception names that line. Residual M-4.
- I-8 (published input, drawn seed): fixed in substance. Residual M-3.

## Findings

### I-1 [fold-1] `mr-sitting verify` has no plate-to-key rule, no result record, and the hot child's plate cannot be marked `verified no`
- Location: note L231-232 (§2.3 synopsis), L369 (§2.8), I2 `hot` block L563 (no `verified` line; I2 example L526-553 hot block likewise).
- Failure: `verify --plan <file> --hand-back <file>` takes no key, root or plate selector. A holder types one plate (root, drawn, existing, grown non-creator ms1, hot child). Nothing says which `verified no` key or root the tool compares it with: all of them in turn, the one whose fingerprint matches, or a name the holder gives. A plate that matches none has no stated outcome (exit 1 "mismatch" is the same code as a wrong passphrase). "Writes nothing" means a successful later verify never clears the `verified no` that mr-gui's per-key warning shows, so the warning cannot be retired. §2.8 L359-361 puts the hot child's plate in the verified units and lets the holder skip it, but I2's `hot` block has no `verified` field, so a skipped hot plate cannot be marked and is outside the "plate the hand-back marks `verified no`" this command is defined for. A spec author must choose all three.
- Fix (§2.12, `hot` bullet, append): "`hot` carries a last line `verified yes|no` as a key block does; a skipped hot-child plate is marked `no`." Fix (§2.3, replace the `verify` entry): "`mr-sitting verify --plan <file> --hand-back <file> [--key <L>|--root <n>|--hot]`: the §2.8 verify step alone, for a plate the hand-back marks `verified no`; the holder types the plate and its passphrase; with a selector it is compared with that block only, without one it is compared with every `verified no` block and the report names each block it matched or failed, and a plate that matches no block is reported as such; exit 0 only when every compared block matched, 1 otherwise; it writes nothing (B38), so the hand-back keeps its `no` and mr-gui offers a typed 'I verified this plate' note, not a rewrite." (Not runnable: the binary does not exist; the text is design.)

### I-2 [fold-1] The verify-later route needs I1 and I2, which a holder and the kit notes do not have
- Location: L369 ("mr-gui's per-key warning names the first command; the kit notes name both, by plate kind"); §2.10 L401-404 (`create` composed from I2 with no verification input); `mr create --help` has no verified/unverified flag (grep count 0).
- Failure (advice lens, followed literally): the kit notes are printed by `create`/mr_codec (`kits/refuges.rs`) from the card; `create` never learns which key is `verified no`, so it cannot print a command "by plate kind" for that key, and printing it for every key tells a holder with a fully verified kit to run a command. The first command needs `--plan <I1>` and `--hand-back <I2>`, files held only by mr-gui's machine (I1 names persons and roles). A cosigner or heir later at home with the steel plate and the kit notes has neither file, and nothing in the note says they are copied into the kit or to the stick. The remedy as printed is unrunnable for the people it is aimed at.
- Fix (§2.8, replace the last two sentences of L369): "The verify-later command needs I1 and I2: mr-gui keeps both with the set's files and, for each key marked `verified no`, saves a copy of the two files with the kit it hands that holder; the kit notes print the command as a fixed sentence for every kit ('if mr-gui marked a plate of this kit `verified no`, run `mr-sitting verify --plan <plan file> --hand-back <hand-back file>` with the two files in the kit'), and mr-gui's per-key warning names the plate kind and, for a root plate, also `mr-sitting child --check --network <net> MR1_CARD`." and add to §2.12 that I1 and I2 are the only session files that survive the wipe.

### I-3 [fold-2] B39's set-id label has no producer: `create --root-label-set-id` refuses without `--root -`, and mr-gui has no root
- Location: L585-591 (§2.13 last paragraph), L205-207 (§4 erratum), §2.10 L406-418 (`--root-record` is only a working name).
- Failure: the paragraph says mr-gui offers the plain label after `create` and cites `create --root-label-set-id` with T24. Ran `mr create --network signet --template-preset owner-heir --height 1 --time 1 --root-label-set-id`: `mr: \`--root-label-set-id\` labels a root plate: give it with \`--root -\``. `--root -` needs the root's words on stdin; mr-gui never holds them (§2.10, B17), and the §2.10 route replaces `--root -` with `--root-record`, which says nothing of the label. The §4 erratum states only "prints it in place of the default and only with `--root -`" and does not say which side moves. A spec author must choose: extend `--root-record` to take the flag and print label plus T24, or have mr-gui compose them (`mr_codec::error::plain_label(n, set_id)` at error.rs:672 and `t24_label_warning(n)` at error.rs:627-ff are `pub`). W6 also has no I3 block for a post-`create` label job, since I3 is wiped.
- Fix (§2.13, replace the sentence "it is therefore offered after `create` accepts the card, by mr-gui, as a separate optional label beside the root plate, never in place of the default label (B39)." with): "it is therefore offered after `create` accepts the card, as a separate optional label beside the root plate, never in place of the default label (B39). `create --root-label-set-id` is accepted with `--root-record` as with `--root -`, and prints the plain label (`mr_codec::error::plain_label`) and T24's warning on stderr; mr-gui shows both and passes the label text to W6 as a plain-label job (no I3 block: the label holds no secret)." and extend the §4 erratum: "...and only with `--root -`: under B39 also with `--root-record` (§2.10)". (Not runnable: `--root-record` does not exist yet.)

### M-1 [fold-2] `hot-floor` omits the successor's `--supersedes` card
- L506-508 lists only `--sibling`, `--bundle-card` and `--retire-child`. `hotrun.rs::history` (the fn at hotrun.rs:70-135) also pushes the `--supersedes` card (owner_own) and each `--compromised`-named `--card`, and spec L21432-21435 says the `--supersedes` card is the history input for its parent. `hot-taken` (L513-516) already handles successors. A literal mr-gui floor for a successor that replaces the hot seat on the same parent is too low; `create` then refuses (check (i), L19495-19500) after the child was shown. Fails closed, needs a successor via mr-sitting plus a hot-seat replacement (two unusual conditions), so Minor. Fix: in L506 after "`--bundle-card` card" insert "(on a successor, also the `--supersedes` card and each card a `--compromised` value names, spec §5d *History*)".

### M-2 [fold-1] A `letters none` root with no `grown root <n>` key verifies nothing and still writes `verified yes`
- L373 and L559: the I-3 fix covers `none` via the grown keys' letters; a plan may hold such a root (T11m's "every mask letter is some key's" is vacuous for `none`). Compares nothing. Fix (§2.11, `root <n>` bullet, append): "A root no `grown root <n>` key uses is refused when the plan is exported."

### M-3 [fold-1] `PUBLISHED_TEST_SEEDS` compares the whole 256 bits, so a different letter slips past
- L56 (§2.5 refusals): a replay of a published seed's 252 holder bits under another plan letter differs in bits 0-3 and passes. Compare entropy bits 4-255 (the holder bits). Fix: replace "compared on the whole 256-bit entropy" with "compared on entropy bits 4-255 (the holder bits, so a different letter does not hide it)". Published drawn-seed raw flips are not printed, so the real path needs an odd input; Minor.

### M-4 [pre] Other texts that say a grown seed carries no passphrase
- `mr_codec::error::root_passphrase_line` (error.rs:625-628, printed in every `--root` run, and fi6/fi7 tests) says "heirs' plates carry no passphrase", which B29 contradicts as L357 does. The §4 line (L211) names only L357. Fix: "`mr_codec::error` L357's and L627's lines".

### M-5 [fold-2] `hot-seat` and the last `hot-path` are two statements of one seat, and the hot parent may be a `?` key
- L497-503: nothing says `hot-seat @<j>`'s path equals the hot seat's `hot-path` line (32r+i, L497-501), nor that the `hot <letter>` parent is a plan key with a known letter (an `existing` `?` key's letter is unknown at export). Fix (§2.11): "`hot-seat @<j>` and the last `hot-path` name one seat and must agree (mr-sitting refuses otherwise); `hot <letter>` names a key whose letter the plan already has, never an `existing` key."

### M-6 [fold-1] Unprivileged user namespaces on CI
- L177-182 says "Linux, unprivileged user namespaces"; where the runner restricts them the parity suite cannot run, and no fallback is named. Not testable here (this machine permits them). Fix: name the check `unshare -rn true` as a CI preflight and the spec's fallback (a sysctl, or a container with its own netns).

### M-7 [fold-1] "also serves" overstates `child --check`
- L369: `mr child --check` (child.rs:208-358) compares each seat's card fingerprint only, not xpubs, and its default walk treats a letter not grown from the plate as "an independent seed" with exit 0. For a correct root plate it works (exit success when one seat matches). Fix: "also serves, as a fingerprint-only check".

### N-1 [fold-2] `hot-floor none` covers two cases
- L508-510: `none` for "`--first-hot-child` attested" and for "no history input at all"; `create` refuses the second (spec L18611). Say mr-gui exports a `hot` line only when one history input exists.

## Case table (check 2), cells that are decided and the deciding line
- Hot child, no history: `hot-floor none` -> search from 0 (L508, `search_above`). Cell: no input at all, N-1.
- Floor `0..14`: start floor+1 (L517). Floor 15 / no free letter: filed.
- hot-taken: seats, lettered entries, successor cards (L513-516); existing letters added once read (L370-371, L516). Parent letter never listed (L515).
- Successor floor: M-1. `--hot-on` (sharing) form: the plan has no cell; outside the note's `hot` line (design concern below).
- Root plate labels: root -> `label default` (L42, L576); drawn -> its letter; set-id label -> I-3.
- Verify later: root plate (child --check, M-7); other plates and hot plate: I-1; inputs: I-2.
- Published input: root and drawn decided (L56); existing seed: no cell (a typed published vector is accepted); filed-level.
- Parity exception: one line, stderr (confirmed by running); other B29-stale text: M-4.
- Namespace parity: decided (L177-182); CI: M-6.

Design concern (ungraded): the plan's `hot` line cannot express `create --hot-on` (sharing the cheap wallet) or a room successor that keeps the hot seat, both of which take an existing child with no search.

C / I / M / N: 0 / 3 / 7 / 1
