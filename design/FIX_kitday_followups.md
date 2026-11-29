# FIX: the kit-day FOLLOWUPS burndown (22 live `owner=sitting-kit-day` lines after mr#225/#228)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-24. Brief: coordinator `briefs/fix-doc-kitday-followups.md` (Brian
2026-11-24: ONE FIX document and ONE mr PR clear every still-live `owner=sitting-kit-day` line). Base: mr
`origin/master` be89efb3e. Every line number below is at be89efb3e. `crates/mr-sitting`, `design/SPEC_sitting_kit_day.md`,
`design/PLAN_sitting_kit_day.md` and `scripts/` are unchanged between 3d4901bc9 (the inputs' head) and be89efb3e
(`git diff --stat` empty), so the inputs' line numbers hold too.

Inputs (decided; this FIX does not re-decide them): coordinator `agent-reports/sort-kitday-followups-1124.md` (28
lines: STALE 6, DIRECT 15, RULING 7) and `agent-reports/architect-kitday-rulings-1124.md` (R1-R7, Q2, Q3, and its
tested patch `all-mr-sitting.diff`). Where they touch the same line the architect wins (R2 absorbs
mr225-s1-http-head-8192; R4 is closed by R2; Q2's narrowed fix replaces the sort's unconditional one).

Sidecars (committed with this FIX; the gate reads them):
- `design/FIX_kitday_followups_texts.py`: every docs OLD -> NEW text of section 4 and the manual texts of section 7, as
  data (section 4 is printed from it).
- `design/FIX_kitday_followups_tests.diff` (645 lines): the RED commit, every test-side change against be89efb3e.
- `design/FIX_kitday_followups_code.diff` (400 lines): the GREEN commit's code, against be89efb3e. Each applies alone
  to be89efb3e (`git apply --check`), and tests then code gives exactly the scratch tree that was run GREEN.
- `scripts/kitday-followups-fix-gate.sh`: the gate (section 8; its header says what it does not cover).

No flag, verb, exit-code scheme, JSON field or public type changes. One new holder text (ST-KIT-14). `mr` is not
touched: no `ci/toolkit-manual.rev` bump; the toolkit's `mr-sitting` chapter changes in lockstep (section 7).

## 0. What changes for the holder

- `kit-write`, `kit-wipe`, `erase-sealed`: Ctrl-C, SIGTERM or SIGHUP no longer leaves `refugium-device-<pid>.bin`
  behind (today: exit 143, the file left; probe in the architect's R5). A signal before picotool's first device step
  stops the command with the new ST-KIT-14, exit 1. A `refugium-sitting` folder of another user in `$XDG_RUNTIME_DIR`
  no longer blocks them (today: ST-KIT-05 with the false reason `is not on tmpfs or ramfs`); an empty `XDG_RUNTIME_DIR`
  now reads `is not set`.
- `sit`: going back to a brought key's plate and changing ST-PL-12 from `n` to `y` after `Steel plates` is done now
  marks `Steel plates` `!` (today it stays done while a plate is owed: Important, Q2).
- `practice`: the emulator page server serves each connection on its own thread, at most 8 at once, so a browser's
  idle speculative connection no longer stalls the page for 5 s; a request head has 5 s from the accept (not 100
  reads) and at most 8,192 bytes to its empty line (today up to 9,215); a stalled response write closes after 5 s. The
  `Steel plates` row end (ST-SH-19) gains `the emulator file was not erased` when the holder left the payload (K11's
  practice `<left>` text, never printed today).
- Nothing else a holder sees: ST-END-17 reads the device flag under the lock it already holds (same text), the practice
  plates file is read with `O_NOFOLLOW`, and the rest is tests, spec, plan and tooling text.

## 1. Scope

The 22 live lines are the sort's DIRECT 15 and RULING 7. The sort's STALE 6 (kitday-r3-m2, -m3, -m4, -n1, -n2,
mr225-s1-sh02-none-erase-promise) are out of scope: the coordinator closes them after the merge. Section 3 maps each
live line to the section that clears it. mr225-s1-pl12-n-to-y-stale is Important (Q2); every other line keeps its grade.

## 2. Decisions taken by this FIX (none is a product point; each is a test, spec-cell or tooling choice)

1. **Row names.** The six new rows are the architect's names. The one new row this FIX adds is
   `ms_kit_practice_none_fill` (mr225-arch-sh30-none-test's third state, which needs the TUI).
2. **mr225-arch-sh30-none-test** pins ST-SH-30's three practice fills in three places: the first fill is already
   pinned whole by `ms_kit_practice_emulator` (its `st_sh_30`); the second (the write started, `Device::May`) is a new
   assert in `ms_kit_practice_emulator_file_errors` leg 1, on the ST-SH-30 that follows ST-SH-31 (the one line-mode
   place it shows); the third (written, then erased, by going back) is the new TUI row `ms_kit_practice_none_fill`.
3. **mr225-s1-sh19-practice-left**'s test is a new assert in `ms_kit_practice_emulator_file_errors` leg 2 (the K7.9
   leave path it already drives): the row end reads, whole, `steel plates: checked on steel: "SEED C"; the emulator file
   was not erased`. No new row.
4. **mr225-fold-end17-check-order-test**: the two cases (`Check::NotRun`, `Check::Failed`, each with the device flag) are
   two more calls in the existing row `ms_sig_term_stuck_worker_falls_back_device` (inner modes `hb_notrun_device`,
   `hb_failed_device`), as `ms_sig_term_stuck_worker_falls_back_handback_checked` does for its two; no new row.
5. **mr225-s1-http-head-8192**'s test is a new leg of `ms_kit_practice_emulator_head_limits` (not a TRACE row): a whole
   head `GET / HTTP/1.1\r\nX: ` + 8,200 `a` + `\r\n\r\n` (8,223 bytes) gets no byte back.
6. **mr225-s2-m1**: `.config/nextest.toml`'s filter is `test(/ms_kit_practice_/)`, one step wider than the sort's
   `ms_kit_practice_emulator`, so the new `ms_kit_practice_none_fill` (which runs the server) is covered too.
7. **R3 and the binding K13 cells.** R3 changes no normative K7.8 text, but K13's Expected cells are binding and three
   of them name the seam's port P for a request (`server_stops`, `not_served`) or leave the 3-run rule and P's origin
   unsaid (`served`, `port_busy`). S12-S16 bring those cells (and their TRACE copies) to what the tests do.
8. **The status line** (s3-r3-m2): the trailers read with `git show -s` are ed8e253fc, 0ec72e50f, af242045d = Claude
   Opus 5.5; ce9b9e53d (labels itself draft 4, folds review r2's I-1 and N-1) and ed4d92c3e (draft 5) = Claude Haiku
   5.5. The sort's "drafts 4 and 5 by Haiku" is half right (draft 4's review r1 fold is Opus); D1 names both, and adds
   that the spec was built by mr#225 and amended by this FIX.
9. **TRACE_mr_sitting.md** carries K13's rows (4 cells, no Catches); every K13 change here is made there too (T-ids).
10. **The plan** (`PLAN_sitting_kit_day.md`) is the executed record: only kitday-r3-m1's prose changes. Its quote of
    K7.8's old sentence is left (plan mode is valid only before the build, G2); section 8 lists the 7 checks of plan
    mode this FIX's spec edits add to the 10 that already fail.
11. **K14** (tests that changed at a62727247) is history and is not edited; the tests that change now are section 6.
12. **Texts the architect left open**: ST-KIT-05's empty-value note (S7: `(exit 2; an empty XDG_RUNTIME_DIR reads is
    not set)`), ST-KIT-14's `<done>` cell (S8), K12's exit 1 clause (S9), K12a's `FAKE_PICOTOOL_SIGNAL` sentence (S10,
    with the fake's 0.2 s wait the patch has) and the K13 note on the added rows (S20).

## 3. The 22 lines and the section that clears each

| Line (grade) | Class | Cleared by |
|---|---|---|
| s3-r3-m1-tui-leg3-stop (M) | DIRECT | S11, T11 (K13/TRACE leg 3 text; the test already stops) |
| s3-r3-m2-status-line-draft (M) | DIRECT | D1 (decision 8) |
| s3-r3-n1-st-sh-grammar (N) | DIRECT | D2 |
| s3-r3-n2-hard-03-sh-19-practice-wording (N) | RULING R1 | no change (R1: keep both texts); the practice `<left>` is printed by mr225-s1-sh19-practice-left |
| s3-r2-m1-emulator-server-concurrency (M) | RULING R2 | code diff emulator.rs; S1, S2; rows `ms_kit_practice_emulator_connections`, `_head_trickle` |
| s3-r2-n2-test-port-flake (N) | RULING R3 | tests diff w1t_tests/kit.rs (printed port, 3-run `served`, own-bind `port_busy`, `no_listener`); S12-S16, T12-T16 |
| kitday-r3-m1 (M) | DIRECT | P1 |
| kitday-r3-n3 (N) | DIRECT | G1 |
| mr225-s1-http-head-8192 (M) | DIRECT, in R2 | code diff emulator.rs (`(p + 4 <= 8192)`); S1; head_limits' new leg (decision 5); MU2 |
| mr225-s1-http-head-5s (M) | RULING R4 (closed by R2) | code diff emulator.rs (watcher thread, no `turns`); S1; row `_head_trickle` |
| mr225-s1-sh19-practice-left (M) | DIRECT | code diff steel.rs `steel_end`; file_errors leg 2 (decision 3); S17, T17; MU6 |
| mr225-s1-pl12-n-to-y-stale (I) | DIRECT, Q2 | code diff session.rs `own_backup_set`; row `ms_kit_pl12_n_to_y_marks_steel`; MU8 |
| mr225-s1-kit-device-file-sigint (M, secret) | RULING R5, Q3 | code diff kit.rs; fake picotool; S4, S8, S9, S10; row `ms_kit_signal_unlinks_device_file`; MN1-MN3; MU9 |
| mr225-s1-kit05-foreign-folder (M) | RULING R6 | code diff wipe.rs `ram_dir`, kit.rs `ready`; S3; row `ms_kit_foreign_folder_does_not_block`; MU10 |
| mr225-s1-nits (N) | RULING R7 | item 1: S6; item 2: code diff steel.rs `read_nofollow` (no row, section 8); item 3 and 7: S5; item 4: code diff kit.rs, S7, row `ms_kit_empty_runtime_is_not_set`, MN1; item 5: no change; item 6: R2 |
| mr225-s2-m1 (M) | DIRECT | `.config/nextest.toml` (tests diff; decision 6) |
| mr225-s2-m2 (M) | DIRECT | served's probes `/x`, `/?a=1` (tests diff); S14, S15, T14, T15; MU1 |
| mr225-s2-m3 (M) | DIRECT | G2 |
| mr225-arch-sh30-none-test (M) | DIRECT | decision 2: file_errors leg 1, row `ms_kit_practice_none_fill`; S18, T18; MU4, MU5 |
| mr225-fold-end17-check-order-test (M) | DIRECT | decision 4; S19, T19; MU7 |
| mr225-fold-end17-device-in-block (N) | DIRECT | code diff wipe.rs (`device_text`, `st_end_17(.., device)`, the flag read in `stop_on_signal`'s one `live()` block) |
| mr225-fold-k8-grammar (N) | DIRECT | D3 |

## 4. Docs delta (exact; texts compare with every run of white space as one space)

Apply each OLD -> NEW once, in its file. The same pairs are `EDITS` in `design/FIX_kitday_followups_texts.py`; the
gate's `docs` stage checks every NEW once and every OLD gone (or only inside its NEW). A NEW with a line break is two
lines in the file. Ids: D = defect text, S = spec K-sections, T = its TRACE copy, P = plan, G = the kit-day plan gate.

**D1** `design/SPEC_sitting_kit_day.md`

OLD:

> Status: draft 4, 2026-11-22, pre-R0 (draft 2 folds Brian's STOP rulings, draft 3 his STOP-4 ruling, draft 4 review r1 and the I-2 ruling, draft 5 Brian's ruling on review r2's M-3; fold by Claude Opus 5.5, claude-opus-5-5).

NEW:

> Status: draft 5, 2026-11-22, pre-R0 (draft 2 folds Brian's STOP rulings, draft 3 his STOP-4 ruling, draft 4 review r1 and the I-2 ruling, then review r2's I-1 and N-1, draft 5 Brian's ruling on review r2's M-3; drafts 2 and 3 and draft 4's review r1 fold by Claude Opus 5.5, claude-opus-5-5; draft 4's review r2 fold and draft 5 by Claude Haiku 5.5, claude-haiku-5-5); built by mr#225; amended after the build by the kit-day FOLLOWUPS fix, 2026-11-24 (`design/FIX_kitday_followups.md`).

**D2** `design/SPEC_sitting_kit_day.md`

OLD:

> ST-SH-30's (served form) and ST-SH-33's empty answer already goes on.

NEW:

> ST-SH-30's (served form) and ST-SH-33's empty answer already mean go on.

**D3** `design/SPEC_sitting_kit_day.md`

OLD:

> so an ST-END-04 printed while it may already carried `<device>`.

NEW:

> so an ST-END-04 printed from then on already carries `<device>`.

**S1** `design/SPEC_sitting_kit_day.md`

OLD:

> It serves one connection at a time and prints nothing: a request head (request line and headers, to the empty line) not read whole within 5 seconds or 8,192 bytes closes the connection with no response;

NEW:

> It serves each connection on a thread of its own, at most 8 at once (a ninth is closed at once with no response), and prints nothing: a request head (request line and headers, to the empty line) not read whole within 5 seconds of the accept, or longer than 8,192 bytes, closes the connection with no response; a response write that makes no progress for 5 seconds closes the connection;

**S2** `design/SPEC_sitting_kit_day.md`

OLD:

> from then on a connect to its port is refused.

NEW:

> from then on a connect to its port is refused, and a connection still open is closed within 5 seconds.

**S3** `design/SPEC_sitting_kit_day.md`

OLD:

> (base §3.5's tmpfs or ramfs test; ST-KIT-05, exit 2)

NEW:

> (base §3.5's tmpfs or ramfs test, without E-SIT-45's check of `refugium-sitting`, a folder these commands never use; ST-KIT-05, exit 2)

**S4** `design/SPEC_sitting_kit_day.md`

OLD:

> and unlinked before the exit whatever the result. K5.1 runs before any device step

NEW:

> and unlinked before the exit whatever the result. Each catches SIGINT, SIGTERM and SIGHUP from its start with a handler that only notes the signal (picotool, started with `exec`, keeps their default action, so a terminal's Ctrl-C still ends it). A signal noted when the RAM folder and K5.1 have passed and before the file is made gives ST-KIT-14, exit 1, and no device step runs; a signal during a device step lets that picotool run end, and the command reports its result as it would without the signal; a signal noted after the file is made and outside a picotool run is not acted on either. Either way the file is overwritten with zeros and unlinked before the exit. K5.1 runs before any device step

**S5** `design/SPEC_sitting_kit_day.md`

OLD:

> (`the packer refused them: <error>`, `record <i> differs`, `<got> records, not <R>`), exit 2

NEW:

> (`the packer refused them: <error>`, `record <i> differs`, `<got> records, not <R>`, `the digest of the records read back differs`; `<error>` is mr-codec's `SealedError` as Rust's `{:?}` prints it, e.g. `BadRecord(0)`; `<i>` counts from 0, as `BadRecord`'s does), exit 2

**S6** `design/SPEC_sitting_kit_day.md`

OLD:

> `root`, `child`, `glossary`, `kit-write`, `kit-wipe`, `erase-sealed`"

NEW:

> `root`, `child`, `practice`, `glossary`, `kit-write`, `kit-wipe`, `erase-sealed`"

**S7** `design/SPEC_sitting_kit_day.md`

OLD:

> this command needs one for the file picotool reads` (exit 2) |

NEW:

> this command needs one for the file picotool reads` (exit 2; an empty `XDG_RUNTIME_DIR` reads `is not set`) |

**S8** `design/SPEC_sitting_kit_day.md`

OLD:

> | ST-KIT-13 | E | `mr-sitting: the file <path> cannot be written: <os error>` (exit 2) |

NEW:

> | ST-KIT-13 | E | `mr-sitting: the file <path> cannot be written: <os error>` (exit 2) |
> | ST-KIT-14 | E | `mr-sitting: stopped by a signal before picotool ran: the SeedHammer was not <done>` (`<done>`: `written` for kit-write and kit-wipe, `erased` for erase-sealed, as ST-KIT-07's; K9; exit 1) |

**S9** `design/SPEC_sitting_kit_day.md`

OLD:

> **1** the device step failed (ST-KIT-07, ST-KIT-11, ST-KIT-12);

NEW:

> **1** the device step failed (ST-KIT-07, ST-KIT-11, ST-KIT-12), or a signal came before it (ST-KIT-14);

**S10** `design/SPEC_sitting_kit_day.md`

OLD:

> that `erase` call leaves the byte at that offset `0x00`). Verbs:

NEW:

> that `erase` call leaves the byte at that offset `0x00`); `FAKE_PICOTOOL_SIGNAL` (`<call number>:<SIG>`: that call first sends SIG, a signal name such as `TERM`, to its parent, mr-sitting, waits 0.2 s, then goes on as usual). Verbs:

**S11** `design/SPEC_sitting_kit_day.md`

OLD:

> (3) as leg 1 in the TUI (the harness of `ms_w1t_practice_e2e_tui`), Enter at the first ST-SH-30 |

NEW:

> (3) as leg 1 in the TUI (the harness of `ms_w1t_practice_e2e_tui`), Enter at the first ST-SH-30, then the test stops after the frame that follows the Enter (`x`, `none` and `y` are not typed) |

**T11** `design/TRACE_mr_sitting.md`

OLD:

> (3) as leg 1 in the TUI (the harness of `ms_w1t_practice_e2e_tui`), Enter at the first ST-SH-30 |

NEW:

> (3) as leg 1 in the TUI (the harness of `ms_w1t_practice_e2e_tui`), Enter at the first ST-SH-30, then the test stops after the frame that follows the Enter (`x`, `none` and `y` are not typed) |

**S12** `design/SPEC_sitting_kit_day.md`

OLD:

> ST-END-02 with no `erase-sealed`; exit 0; a TCP connect to `127.0.0.1:P` fails with `ConnectionRefused` while ST-SH-30 waits;

NEW:

> ST-END-02 with no `erase-sealed`; exit 0; while ST-SH-30 waits and after the run, no LISTEN row of `/proc/net/tcp` has the inode of a socket of the test's process (P itself may be another test's);

**T12** `design/TRACE_mr_sitting.md`

OLD:

> ST-END-02 with no `erase-sealed`; exit 0; a TCP connect to `127.0.0.1:P` fails with `ConnectionRefused` while ST-SH-30 waits;

NEW:

> ST-END-02 with no `erase-sealed`; exit 0; while ST-SH-30 waits and after the run, no LISTEN row of `/proc/net/tcp` has the inode of a socket of the test's process (P itself may be another test's);

**S13** `design/SPEC_sitting_kit_day.md`

OLD:

> in each leg a `GET /` on P while ST-SH-08 waits gives 200 with body `<p>emu</p>`; after the session's run returns (leg 1 through End, leg 2 through ST-END-04), a TCP connect to `127.0.0.1:P` fails with `ConnectionRefused`

NEW:

> in each leg, Q the port the first ST-SH-30 names, a `GET /` on Q while ST-SH-08 waits gives 200 with body `<p>emu</p>`; after the session's run returns (leg 1 through End, leg 2 through ST-END-04), a TCP connect to `127.0.0.1:Q` fails with `ConnectionRefused`

**T13** `design/TRACE_mr_sitting.md`

OLD:

> in each leg a `GET /` on P while ST-SH-08 waits gives 200 with body `<p>emu</p>`; after the session's run returns (leg 1 through End, leg 2 through ST-END-04), a TCP connect to `127.0.0.1:P` fails with `ConnectionRefused`

NEW:

> in each leg, Q the port the first ST-SH-30 names, a `GET /` on Q while ST-SH-08 waits gives 200 with body `<p>emu</p>`; after the session's run returns (leg 1 through End, leg 2 through ST-END-04), a TCP connect to `127.0.0.1:Q` fails with `ConnectionRefused`

**S14** `design/SPEC_sitting_kit_day.md`

OLD:

> the seam port P is one the test took from a bind of `127.0.0.1:0` and closed; while ST-SH-30 waits, the test sends `GET /`, `GET /index.html`, `GET /wasm_exec.js`, `GET /emu.wasm`, `GET /refugium-emulator-<plan-id>.bin`, `GET /../index.html`, `GET /emu.wasm/`, `HEAD /` and `POST /` to `127.0.0.1:P`, one connection each

NEW:

> the seam port P is one the test took from a bind of `127.0.0.1:0` and closed (a run whose ST-SH-30 names another port, P having been taken first, is answered to its end and run again, at most 3 runs; 3 such runs fail the row); while ST-SH-30 waits, the test sends `GET /`, `GET /index.html`, `GET /wasm_exec.js`, `GET /emu.wasm`, `GET /refugium-emulator-<plan-id>.bin`, `GET /../index.html`, `GET /emu.wasm/`, `GET /x`, `GET /?a=1`, `HEAD /` and `POST /` to `127.0.0.1:P`, one connection each

**T14** `design/TRACE_mr_sitting.md`

OLD:

> the seam port P is one the test took from a bind of `127.0.0.1:0` and closed; while ST-SH-30 waits, the test sends `GET /`, `GET /index.html`, `GET /wasm_exec.js`, `GET /emu.wasm`, `GET /refugium-emulator-<plan-id>.bin`, `GET /../index.html`, `GET /emu.wasm/`, `HEAD /` and `POST /` to `127.0.0.1:P`, one connection each

NEW:

> the seam port P is one the test took from a bind of `127.0.0.1:0` and closed (a run whose ST-SH-30 names another port, P having been taken first, is answered to its end and run again, at most 3 runs; 3 such runs fail the row); while ST-SH-30 waits, the test sends `GET /`, `GET /index.html`, `GET /wasm_exec.js`, `GET /emu.wasm`, `GET /refugium-emulator-<plan-id>.bin`, `GET /../index.html`, `GET /emu.wasm/`, `GET /x`, `GET /?a=1`, `HEAD /` and `POST /` to `127.0.0.1:P`, one connection each

**S15** `design/SPEC_sitting_kit_day.md`

OLD:

> the 8 bytes; the other five: `HTTP/1.1 404 Not Found`, `Content-Length: 0`, empty body;

NEW:

> the 8 bytes; the other seven: `HTTP/1.1 404 Not Found`, `Content-Length: 0`, empty body;

**T15** `design/TRACE_mr_sitting.md`

OLD:

> the 8 bytes; the other five: `HTTP/1.1 404 Not Found`, `Content-Length: 0`, empty body;

NEW:

> the 8 bytes; the other seven: `HTTP/1.1 404 Not Found`, `Content-Length: 0`, empty body;

**S16** `design/SPEC_sitting_kit_day.md`

OLD:

> but the test holds a listener on `127.0.0.1:P` for the whole session

NEW:

> but the test holds a listener on `127.0.0.1:P` for the whole session (P the port of the test's own bind of `127.0.0.1:0`, held from that bind)

**T16** `design/TRACE_mr_sitting.md`

OLD:

> but the test holds a listener on `127.0.0.1:P` for the whole session

NEW:

> but the test holds a listener on `127.0.0.1:P` for the whole session (P the port of the test's own bind of `127.0.0.1:0`, held from that bind)

**S17** `design/SPEC_sitting_kit_day.md`

OLD:

> (`<path>` the file's absolute path in the RAM folder), with no `exposed`; the run ends exit 0 and the RAM folder is gone

NEW:

> (`<path>` the file's absolute path in the RAM folder), then ST-SH-19 reading, whole, `steel plates: checked on steel: "SEED C"; the emulator file was not erased`, with no `exposed`; the run ends exit 0 and the RAM folder is gone

**T17** `design/TRACE_mr_sitting.md`

OLD:

> (`<path>` the file's absolute path in the RAM folder), with no `exposed`; the run ends exit 0 and the RAM folder is gone

NEW:

> (`<path>` the file's absolute path in the RAM folder), then ST-SH-19 reading, whole, `steel plates: checked on steel: "SEED C"; the emulator file was not erased`, with no `exposed`; the run ends exit 0 and the RAM folder is gone

**S18** `design/SPEC_sitting_kit_day.md`

OLD:

> then ST-SH-30 again, no ST-SH-32 until the retry;

NEW:

> then ST-SH-30 again, ending `, or type none to cut no more steel plates (mr-sitting then erases the emulator file)`, no ST-SH-32 until the retry;

**T18** `design/TRACE_mr_sitting.md`

OLD:

> then ST-SH-30 again, no ST-SH-32 until the retry;

NEW:

> then ST-SH-30 again, ending `, or type none to cut no more steel plates (mr-sitting then erases the emulator file)`, no ST-SH-32 until the retry;

**S19** `design/SPEC_sitting_kit_day.md`

OLD:

> the inner test with a hand-back registered, `Check::Passed` and `wipe::register_device(true)` | exit 1; the last stderr line is ST-END-17 ending `anything else; the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed, then destroy the plates password paper.` and the rest of ST-END-04's `<device>` |

NEW:

> the inner test with a hand-back registered, `Check::Passed` and `wipe::register_device(true)`; then with `Check::NotRun`, then with `Check::Failed`, each with `wipe::register_device(true)` | exit 1; the last stderr line is ST-END-17 ending `anything else; the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed, then destroy the plates password paper.` and the rest of ST-END-04's `<device>`; with `Check::NotRun` and `Check::Failed`, ST-END-17's check clause (`; the phone wallet check was not run: …` and `; the wallet check failed: …`) comes after `anything else` and before `<device>` |

**T19** `design/TRACE_mr_sitting.md`

OLD:

> the inner test with a hand-back registered, `Check::Passed` and `wipe::register_device(true)` | exit 1; the last stderr line is ST-END-17 ending `anything else; the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed, then destroy the plates password paper.` and the rest of ST-END-04's `<device>` |

NEW:

> the inner test with a hand-back registered, `Check::Passed` and `wipe::register_device(true)`; then with `Check::NotRun`, then with `Check::Failed`, each with `wipe::register_device(true)` | exit 1; the last stderr line is ST-END-17 ending `anything else; the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed, then destroy the plates password paper.` and the rest of ST-END-04's `<device>`; with `Check::NotRun` and `Check::Failed`, ST-END-17's check clause (`; the phone wallet check was not run: …` and `; the wallet check failed: …`) comes after `anything else` and before `<device>` |

**S20** `design/SPEC_sitting_kit_day.md`

OLD:

> | ms_kit_help | K9.4 | `mr-sitting --help`; `mr-sitting kit-write --help` | the K9.4 lines | |

NEW:

> | ms_kit_help | K9.4 | `mr-sitting --help`; `mr-sitting kit-write --help` | the K9.4 lines | |
> | ms_kit_pl12_n_to_y_marks_steel | K7.6 (unit, `crates/mr-sitting/src/session/steel_tests.rs`) | `plan-full.txt`, a RAM folder set (so `Steel plates` is listed), made = brought key `K` (own, 32 bytes `0xaa`); plate `SEED K` with ST-PL-12 answered `n` (its own backup, not in the steel set), every other plate `Checked` on steel, `Steel plates` done; then plate `SEED K` again with the answer `y` | `SEED K` is in the steel set and owed, and `Steel plates` is marked `!` | an `n` to `y` change that leaves `Steel plates` done while a plate is owed |
> | ms_kit_practice_emulator_connections | K7.8 | seam, line mode (unit, `crates/mr-sitting/src/`): `ms_kit_practice_emulator_served`'s case and seam; while the first ST-SH-30 waits, to the port Q it names: (1) one idle connection, then `GET /` on another; (2) 8 idle connections, then a ninth `GET /` (tried up to 10 times, 100 ms apart, while one is answered: the server had not yet taken all 8); (3) the 8 closed, then `GET /` | (1) `HTTP/1.1 200 OK` within 2 s; (2) the ninth reads no byte and is closed (end of input or a reset) within 2 s; (3) `HTTP/1.1 200 OK` within 2 s; the run ends exit 0 | one connection at a time (an idle browser connection stalls the page); no bound on connections |
> | ms_kit_practice_emulator_head_trickle | K7.8 | as `ms_kit_practice_emulator_connections`, to Q: `GET / HTTP/1.1\r\nX: `, then 150 single bytes `a` 10 ms apart (`TCP_NODELAY`), then `\r\n\r\n` | the response starts `HTTP/1.1 200 OK` | a 5 s bound counted in reads (100 reads close a head sent in many small pieces after about 1 s) |
> | ms_kit_practice_none_fill | K7.2 step 1, K11 ST-SH-30 (TUI unit) | frame: `practice one-seed`, the seam of `ms_kit_practice_emulator_served`; Enter until ST-SH-30, Enter (the write), Esc, Enter on `Seed C`, `y`, Enter at ST-SH-33 (the erase), Enter, Esc, Enter on `Steel plates` | the first ST-SH-30 ends `or type none to cut no steel plate in this practice`; after the erase, ST-SH-30 holds `Press Enter when it is open, or type none to cut no more steel plates in this practice`, with neither `(mr-sitting then erases the emulator file)` nor `cut no steel plate in this practice` on the screen (the second fill, while the file may hold the payload, is `ms_kit_practice_emulator_file_errors`'s leg 1) | a practice `<none>` fill keyed on "a write has run" alone |
> | ms_kit_signal_unlinks_device_file | K9, K9.3, K11 ST-KIT-14, K12a | `mr-sitting erase-sealed` with the region all `0x5a` and `FAKE_PICOTOOL_SIGNAL=2:<SIG>`, for `TERM`, `INT` and `HUP`; then `FAKE_PICOTOOL_SIGNAL=1:TERM` for `erase-sealed` and for `kit-wipe` | first three: exit 0, ST-KIT-10, 3 fake calls; last two: exit 1, stderr exactly ST-KIT-14 with `erased` (erase-sealed) and `written` (kit-wipe), the fake log exactly `version`; every run leaves no `refugium-device-` file in `$XDG_RUNTIME_DIR` | a signal that ends the command with its device file left behind |
> | ms_kit_foreign_folder_does_not_block | K9 (no E-SIT-45 check), ST-KIT-05 | `unshare -rm sh -c` making `$XDG_RUNTIME_DIR/refugium-sitting`, bind-mounting `/usr` on it (another user's folder inside the namespace; the run fails unless its owner then differs from the caller), then `exec` of `mr-sitting erase-sealed` | exit 0; stderr exactly ST-KIT-10; no `refugium-device-` file | a kit command blocked by a folder it never uses |
> | ms_kit_empty_runtime_is_not_set | K11 ST-KIT-05 | `mr-sitting kit-wipe` with `XDG_RUNTIME_DIR` set to the empty string | exit 2; stderr exactly `mr-sitting: no RAM-only folder was found (XDG_RUNTIME_DIR is not set): this command needs one for the file picotool reads` | an empty value reported as `is not on tmpfs or ramfs` |
> 
> Rows added by the kit-day FOLLOWUPS fix (`design/FIX_kitday_followups.md`, 2026-11-24, after the build; RED state at be89efb3e): `ms_kit_pl12_n_to_y_marks_steel`, `ms_kit_practice_emulator_connections`, `ms_kit_practice_emulator_head_trickle`, `ms_kit_practice_none_fill`, `ms_kit_signal_unlinks_device_file`, `ms_kit_foreign_folder_does_not_block`, `ms_kit_empty_runtime_is_not_set`.

**T20** `design/TRACE_mr_sitting.md`

Append after the file's last line (the `ms_kit_practice_emulator_wiped` row), one row per line:

> | ms_kit_pl12_n_to_y_marks_steel | K7.6 (unit, `crates/mr-sitting/src/session/steel_tests.rs`) | `plan-full.txt`, a RAM folder set (so `Steel plates` is listed), made = brought key `K` (own, 32 bytes `0xaa`); plate `SEED K` with ST-PL-12 answered `n` (its own backup, not in the steel set), every other plate `Checked` on steel, `Steel plates` done; then plate `SEED K` again with the answer `y` | `SEED K` is in the steel set and owed, and `Steel plates` is marked `!` |
> | ms_kit_practice_emulator_connections | K7.8 | seam, line mode (unit, `crates/mr-sitting/src/`): `ms_kit_practice_emulator_served`'s case and seam; while the first ST-SH-30 waits, to the port Q it names: (1) one idle connection, then `GET /` on another; (2) 8 idle connections, then a ninth `GET /` (tried up to 10 times, 100 ms apart, while one is answered: the server had not yet taken all 8); (3) the 8 closed, then `GET /` | (1) `HTTP/1.1 200 OK` within 2 s; (2) the ninth reads no byte and is closed (end of input or a reset) within 2 s; (3) `HTTP/1.1 200 OK` within 2 s; the run ends exit 0 |
> | ms_kit_practice_emulator_head_trickle | K7.8 | as `ms_kit_practice_emulator_connections`, to Q: `GET / HTTP/1.1\r\nX: `, then 150 single bytes `a` 10 ms apart (`TCP_NODELAY`), then `\r\n\r\n` | the response starts `HTTP/1.1 200 OK` |
> | ms_kit_practice_none_fill | K7.2 step 1, K11 ST-SH-30 (TUI unit) | frame: `practice one-seed`, the seam of `ms_kit_practice_emulator_served`; Enter until ST-SH-30, Enter (the write), Esc, Enter on `Seed C`, `y`, Enter at ST-SH-33 (the erase), Enter, Esc, Enter on `Steel plates` | the first ST-SH-30 ends `or type none to cut no steel plate in this practice`; after the erase, ST-SH-30 holds `Press Enter when it is open, or type none to cut no more steel plates in this practice`, with neither `(mr-sitting then erases the emulator file)` nor `cut no steel plate in this practice` on the screen (the second fill, while the file may hold the payload, is `ms_kit_practice_emulator_file_errors`'s leg 1) |
> | ms_kit_signal_unlinks_device_file | K9, K9.3, K11 ST-KIT-14, K12a | `mr-sitting erase-sealed` with the region all `0x5a` and `FAKE_PICOTOOL_SIGNAL=2:<SIG>`, for `TERM`, `INT` and `HUP`; then `FAKE_PICOTOOL_SIGNAL=1:TERM` for `erase-sealed` and for `kit-wipe` | first three: exit 0, ST-KIT-10, 3 fake calls; last two: exit 1, stderr exactly ST-KIT-14 with `erased` (erase-sealed) and `written` (kit-wipe), the fake log exactly `version`; every run leaves no `refugium-device-` file in `$XDG_RUNTIME_DIR` |
> | ms_kit_foreign_folder_does_not_block | K9 (no E-SIT-45 check), ST-KIT-05 | `unshare -rm sh -c` making `$XDG_RUNTIME_DIR/refugium-sitting`, bind-mounting `/usr` on it (another user's folder inside the namespace; the run fails unless its owner then differs from the caller), then `exec` of `mr-sitting erase-sealed` | exit 0; stderr exactly ST-KIT-10; no `refugium-device-` file |
> | ms_kit_empty_runtime_is_not_set | K11 ST-KIT-05 | `mr-sitting kit-wipe` with `XDG_RUNTIME_DIR` set to the empty string | exit 2; stderr exactly `mr-sitting: no RAM-only folder was found (XDG_RUNTIME_DIR is not set): this command needs one for the file picotool reads` |

**P1** `design/PLAN_sitting_kit_day.md`

OLD:

> the trace scripts and their self-tests, `ci/repro/vendor-freshness.sh`; with `TOOLKIT_REPO` set,

NEW:

> the trace scripts and their self-tests; with `TOOLKIT_REPO` set,

**G1** `scripts/plan-gate-sitting-kit-day.sh`

OLD:

> bash "$0" green G7

NEW:

> bash "$root/scripts/plan-gate-sitting-kit-day.sh" green G7

**G2** `scripts/plan-gate-sitting-kit-day.sh`

OLD:

> #   (default mode; SKIP_PICOTOOL=1 skips its picotool leg).
> #

NEW:

> #   (default mode; SKIP_PICOTOOL=1 skips its picotool leg).
> #   The plan mode is valid only before the build: the spec and plan counts it checks moved with the build (at mr#225's head it fails 10 checks).
> #

## 5. Code delta and mutants

The code is `design/FIX_kitday_followups_code.diff` (apply with `git apply`; it is the architect's tested patch for
emulator.rs, kit.rs, session.rs and wipe.rs's `ram_dir`, plus this FIX's three edits). In words, per file:

- `emulator.rs` (R2, R4, http-head-8192): `MAX_CONNECTIONS = 8`; `serve` spawns one 256 KiB thread per accepted
  connection and drops a ninth unanswered; `files` in an `Arc`; `head` runs a 64 KiB watcher thread whose
  `recv_timeout(5 s)` sets `late` (no clock read, so `m9_tip_never_reads_clock` still passes), the 100-`turns` count is
  gone; the head test is `if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") { return (p + 4 <=
  8192).then_some(buf); }` before the `buf.len() > 8192` test; the response is written in a loop that stops at the stop
  flag, a zero write or an error (SO_SNDTIMEO 5 s); module and `Server` doc lines say "a thread per connection".
- `kit.rs` (R5, R6, R7 item 4): `SIGNALLED`, `on_signal`, `catch_signals()` (SIGINT, SIGTERM, SIGHUP, `SA_RESTART`,
  handler only stores the flag), `stopped(done)` printing ST-KIT-14 and giving 1; `catch_signals()` is the first
  statement of `kit_write`, `kit_wipe` and `erase_sealed`, and `stopped("written")` / `stopped("written")` /
  `stopped("erased")` runs right after `ready()` returns Ok, before `DeviceFile::create`; `ready()` reads
  `XDG_RUNTIME_DIR` with `.filter(|v| !v.is_empty())` and checks it with `crate::wipe::ram_dir`.
- `wipe.rs`: `runtime_dir_as` ends in the new `pub fn ram_dir(p: PathBuf) -> Option<PathBuf>` (absolute, a directory,
  statfs tmpfs or ramfs) after its foreign check (R6). This FIX (end17-device-in-block): `device_end04()` becomes
  `device_text(live().device)`, the body moving to `fn device_text(device: bool) -> String`; `st_end_17(path, check)`
  becomes `st_end_17(path, check, device: bool)` and calls `device_text(device)`; `stop_on_signal` takes `l.device`
  in the same `live()` block as `dir`, `lock`, `hand_back` and `check`, and passes it.
- `session.rs` (Q2): both ST-PL-12 sites call `self.own_backup_set(i, ..)`; the new method marks `Steel plates` stale
  (`steps.stale_steel()`, `sync_steps()`) when the answer goes from `n` to `y` and the plate is `Steel::Owed`.
- `session/steel.rs` (this FIX): `steel_end` pushes `ST_SH_19_LEFT_PRACTICE` (`"the emulator file was not erased"`,
  K11 ST-SH-19's practice text) when `self.device == Device::Left` in practice, `ST_SH_19_LEFT` in a sitting (today the
  practice gets nothing); the practice write reads the plates file with `read_nofollow(&r.file_path("plates"))` (R7
  item 2) in place of `std::fs::read`.

The tests are `design/FIX_kitday_followups_tests.diff`: the seven new rows (section 6), the tests that change (section
6), `.config/nextest.toml`, and the fake picotool's `FAKE_PICOTOOL_SIGNAL` (K12a) with its header comment.

**Mutants** (the gate's `mutants` stage applies each to the GREEN tree and runs the named row; each must fail it):

| Mutant | File: OLD -> NEW | Killed by |
|---|---|---|
| MU1 | emulator.rs: `"/" \| "/index.html" => Some(0),` -> `p if p == "/index.html" \|\| p.split('?').next() == Some("/") => Some(0),` (a query is `/`) | ms_kit_practice_emulator_served (`/?a=1`) |
| MU2 | emulator.rs: `return (p + 4 <= 8192).then_some(buf);` -> `return Some(buf);` | ms_kit_practice_emulator_head_limits (8,223-byte head) |
| MU3 | emulator.rs: `MAX_CONNECTIONS: usize = 8` -> `= 1000` | ms_kit_practice_emulator_connections |
| MU4 | steel.rs practice `<none>`: `else if self.device == Device::May {` -> `else if self.wrote_any {` | ms_kit_practice_none_fill |
| MU5 | steel.rs practice `<none>`: the same line -> `else if false {` | ms_kit_practice_emulator_file_errors (leg 1) |
| MU6 | steel.rs: `ST_SH_19_LEFT_PRACTICE.to_owned()` -> `ST_SH_19_LEFT.to_owned()` | ms_kit_practice_emulator_file_errors (leg 2) |
| MU7 | wipe.rs `st_end_17`: `{clause}{}` -> `{}{clause}` | ms_sig_term_stuck_worker_falls_back_device |
| MU8 | session.rs: `if was && !own && self.plates[i].steel == Steel::Owed {` -> `if false {` | ms_kit_pl12_n_to_y_marks_steel |
| MU9 | kit.rs: `if let Some(code) = stopped("erased") {` -> `if let Some(code) = None::<u8> {` | ms_kit_signal_unlinks_device_file |
| MU10 | kit.rs: `.and_then(\|v\| crate::wipe::ram_dir(PathBuf::from(v)))` -> `.and_then(\|_\| crate::wipe::runtime_dir())` | ms_kit_foreign_folder_does_not_block |

MU4 and MU5 are the sort's "swap the first two branches" plant split in two (each branch alone). Not mutated:
`read_nofollow` (no API places a link between the practice write and its read; no row can see it, R7 item 2).

## 6. Rows, RED on the base, and the tests that change

**New rows** (seven; K13 rows in S20, TRACE rows in T20; each test function carries the name exactly):

| Row | Where | RED at be89efb3e |
|---|---|---|
| ms_kit_pl12_n_to_y_marks_steel | `src/session/steel_tests.rs` | FAIL: `panicked at crates/mr-sitting/src/session/steel_tests.rs:257:5: Steel plates is marked `!`` |
| ms_kit_practice_emulator_connections | `src/w1t_tests/kit.rs` g6 | FAIL: `panicked at crates/mr-sitting/src/w1t_tests/kit.rs:1089:22: answered within 2 s beside an idle connection` |
| ms_kit_practice_emulator_head_trickle | `src/w1t_tests/kit.rs` g6 | FAIL: `panicked at crates/mr-sitting/src/w1t_tests/kit.rs:1150:17: a head in 150 segments over about 1.5 s is served: ""` |
| ms_kit_practice_none_fill | `src/w1t_tests/kit.rs` g6 | PASS (pins today's code; MU4 kills it) |
| ms_kit_signal_unlinks_device_file | `tests/kit.rs` | FAIL: `panicked at crates/mr-sitting/tests/kit.rs:1268:9: assertion `left == right` failed: TERM:` `left: -1` `right: 0` (killed by SIGTERM) |
| ms_kit_foreign_folder_does_not_block | `tests/kit.rs` | FAIL: `panicked at crates/mr-sitting/tests/kit.rs:1335:5: ... mr-sitting: no RAM-only folder was found (XDG_RUNTIME_DIR is not on tmpfs or ramfs): ...` `left: Some(2)` `right: Some(0)` |
| ms_kit_empty_runtime_is_not_set | `tests/kit.rs` | FAIL: `panicked at crates/mr-sitting/tests/kit.rs:1354:5:` `left: "mr-sitting: no RAM-only folder was found (XDG_RUNTIME_DIR is not on tmpfs or ramfs): ..."` `right: "... (XDG_RUNTIME_DIR is not set): ..."` |

**Tests that change** (eight existing tests, all in this FIX's tests diff):

| Test | Change | RED at be89efb3e |
|---|---|---|
| ms_kit_practice_emulator_file_errors | leg 1: the ST-SH-30 after ST-SH-31 ends with the `(mr-sitting then erases the emulator file)` fill; leg 2: the ST-SH-19 line `steel plates: checked on steel: "SEED C"; the emulator file was not erased` after ST-SH-36 | FAIL (leg 2): `panicked at crates/mr-sitting/src/w1t_tests/kit.rs:611:32: no such line after 57` (today's line: `steel plates: checked on steel: \"SEED C\"`); leg 1's assert passes today (MU5 kills it) |
| ms_kit_practice_emulator_head_limits | a whole head of 8,223 bytes gets no byte | FAIL: `panicked at crates/mr-sitting/src/w1t_tests/kit.rs:1020:17:` `left: "HTTP/1.1 200 OK\r\nContent-Type: text/html"` `right: ""` |
| ms_kit_practice_emulator_served | R3: up to 3 runs, requests to the printed port; probes `/x`, `/?a=1` | PASS (MU1 kills it) |
| ms_kit_practice_emulator | R3: `want30` from the printed port | PASS |
| ms_kit_practice_emulator_port_busy | R3: P from the test's own held bind, not `free_port` | PASS |
| ms_kit_practice_emulator_server_stops | R3: requests and `refused` on the printed port Q | PASS |
| ms_kit_practice_emulator_not_served | R3: `refused(port)` -> `no_listener()` | PASS |
| ms_sig_term_stuck_worker_falls_back_device | two more calls: `hb_notrun_device`, `hb_failed_device` (inner test modes) | PASS (MU7 kills it) |

RED run (tests diff applied to be89efb3e, code unchanged; `cargo nextest run --locked -p mr-sitting --no-fail-fast`):
`420 tests run: 412 passed, 8 failed, 1 skipped`; the 8 FAILs are exactly the six RED new rows and the two RED changed
tests above.

**Measured, not grepped**: the code diff alone on be89efb3e (the tests unchanged), the full workspace suite
(`cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast`): `5332 tests run: 5332 passed (32 slow), 35 skipped`. So no
existing test breaks from the code; the tests that change are the eight this FIX edits (the R3 flake fix, the
pins of the DIRECT lines, head_limits' new leg).

GREEN (tests and code, the scratch tree): `5339 tests run: 5338 passed (3 slow), 1 failed, 35 skipped` (full workspace); the one FAIL was `rootchild::ms_cli_args_and_version` (`left: "mr-sitting 0.1.0-alpha.2 (9a6f40ad)\n"` `right: "... (9a6f40ad-dirty)\n"`: the tree was edited during the run), rerun on the committed tree: `1 test run: 1 passed`. `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`: exit 0; `cargo fmt --all --check`: clean (after one `cargo fmt` of the new TUI row, already in the tests diff).

## 7. Toolkit manual lockstep (mnemonic-toolkit `docs/manual/src/40-cli-reference/46-mr-sitting.md`, master 00947cb7)

The chapter lists the kit commands' texts (ST-KIT-05, -07, ...) and exit codes, so ST-KIT-14 goes in. No CI job of
either repo lints this chapter (grep of both repos' `.github`, `ci` and the manual's Makefile: no `mr-sitting`), so
`ci/toolkit-manual.rev` (which pins the `mr` chapter) is not bumped; the toolkit PR merges first, as the rule says.
Texts are `MANUAL` in the texts sidecar; the gate's `manual` stage checks them.

- **MN1** (`kit-write`, the paragraph after Flags): OLD `It needs a RAM-only folder (`$XDG_RUNTIME_DIR` on tmpfs or
  ramfs) for the one file picotool reads, `refugium-device-<pid>.bin`, which it unlinks before it exits.` NEW `It needs a
  RAM-only folder (`$XDG_RUNTIME_DIR` on tmpfs or ramfs; an empty value counts as not set; the `refugium-sitting` folder
  `sit` makes in it is not checked) for the one file picotool reads, `refugium-device-<pid>.bin`, which it overwrites
  with zeros and unlinks before it exits, also when a signal stops it. A signal (Ctrl-C, SIGTERM, SIGHUP) that comes before the device file is made stops the command there once its checks pass (ST-KIT-14, exit 1; a Ctrl-C while `picotool version` runs ends that run, and ST-KIT-09 says so); Ctrl-C in its terminal during a device step
  also ends picotool, and that step is reported as failed (ST-KIT-07); a signal sent to mr-sitting alone lets the step
  end, and the command reports its result.` (`kit-wipe` and `erase-sealed` say "Its prerequisites are `kit-write`'s".)
- **MN2**, inserted three times, each as its own block followed by one empty line: (a) in `kit-write`'s What it prints,
  after the ST-KIT-07 block and before `**ST-KIT-09:**`; (b) in `kit-wipe`'s, after its ST-KIT-07 block, before
  `## \`mr-sitting erase-sealed\``; (c) in `erase-sealed`'s, after the ST-KIT-12 block, before `## \`mr-sitting
  glossary\``. The block: a line `**ST-KIT-14:**`, an empty line, then `> mr-sitting: stopped by a signal before
  picotool ran: the SeedHammer was not \<done\>`.
- **MN3** (Exit codes, row 1): OLD `` `kit-write`, `kit-wipe`, `erase-sealed`: the device step failed (ST-KIT-07,
  ST-KIT-11, ST-KIT-12). | `` NEW `` `kit-write`, `kit-wipe`, `erase-sealed`: the device step failed (ST-KIT-07,
  ST-KIT-11, ST-KIT-12), or a signal came before it (ST-KIT-14). | ``.

Measured on a toolkit worktree at 00947cb7 with MN1-MN3 applied: the gate's `manual` stage prints `ok` for MN1 old gone, MN1 new (1), MN2 new (3), MN3 old gone, MN3 new (1), `GATE: PASS`.

## 8. Gate

`scripts/kitday-followups-fix-gate.sh` (stages and what it does not cover: its header). For the build: `pre` on the
branch before the RED commit; then, after GREEN, the default stages (`docs code rows changed trace kitday`), `mutants`,
and `manual` with `TOOLKIT=<the toolkit PR's worktree>`; plus the repo's phase-close commands (CLAUDE.md: full
nextest, doc tests, fmt, clippy, cargo doc, vendor freshness, the trace scripts) and the parity suite.

Measured on this FIX's scratch tree (base be89efb3e + both diffs + section 4):

`bash scripts/kitday-followups-fix-gate.sh docs code rows changed trace kitday mutants` (one run, log kept by the
author): `GATE: PASS`, 115 `ok` lines:
- docs: every OLD gone (or only inside its NEW) and every NEW once; the 7 K13 rows once each.
- code: every marker present; `turns` gone from emulator.rs; `.config/nextest.toml` override present.
- rows: `7 tests run: 7 passed, 414 skipped`. changed: `8 tests run: 8 passed, 413 skipped`.
- trace: trace-quote-check `0 new, 195 allowlisted; 0 stale allowlist entries; 0 unparsed`; trace-runs-check
  `627 misses: 0 new, 627 allowlisted; 0 stale allowlist entries`.
- kitday: `ok: kit-day spec gate fails only its tests check`; `ok: ... plan gate: 19 passed, 17 failed`.
- mutants: `ok: MU1 killed by ms_kit_practice_emulator_served` ... `ok: MU10 killed by
  ms_kit_foreign_folder_does_not_block`, all ten; every file back to its starting bytes.

`pre` on this FIX's branch (be89efb3e plus the FIX files): `GATE: PASS`, 103 `ok` lines (every OLD once and NEW absent,
no new row `fn`, no marker, no `.config/nextest.toml`, both diffs apply). `manual`: section 7.

**The kit-day gates** (the architect could not run them without the spec edits):
- `scripts/spec-gate-sitting-kit-day.sh` (default mode, `SKIP_PICOTOOL=1`): at be89efb3e and after this FIX, quotes,
  anchors, ids (`58 K11 ids, 44 ST-SH/ST-KIT used` before, `59 K11 ids, 45 ST-SH/ST-KIT used` after: ST-KIT-14 is defined) and split PASS; `tests` FAILs at both (it asserts that no K13
  row exists yet and that K14's old names exist: true only before the build). No new failure.
- `scripts/plan-gate-sitting-kit-day.sh plan`: at be89efb3e `plan gate: 20 passed, 10 failed`; after this FIX `plan
  gate: 19 passed, 17 failed`. The 7 more: the coverage tsv's ids ST-SH-19, ST-SH-30, ST-SH-33, ST-KIT-05, ST-KIT-10,
  ST-KIT-14 (the new rows name them) and `every quoted sentence occurs in the spec` (the plan quotes K7.8's old `It
  serves one connection at a time and prints nothing`). Plan mode is valid only before the build (G2 says so in the
  gate's header); the gate's `kitday` stage pins these two counts so a further drift is seen.
- `python3 scripts/trace-quote-check.py`: exit 0, `0 new` misses, `0 stale` (TRACE_mr_v0_1 only; TRACE_mr_sitting.md is
  not quote-checked by any script). `python3 scripts/trace-runs-check.py`: exit 0, `0 new`.

## 9. Spec sentence to row

| Spec sentence (after this FIX) | Row |
|---|---|
| K7.8 "each connection on a thread of its own, at most 8 at once (a ninth is closed at once with no response)" | ms_kit_practice_emulator_connections |
| K7.8 "not read whole within 5 seconds of the accept" | ms_kit_practice_emulator_head_trickle (5 s from the accept, not reads); head_limits (closed by 7 s) |
| K7.8 "or longer than 8,192 bytes" | ms_kit_practice_emulator_head_limits (8,223-byte whole head; 9,000 with no empty line) |
| K7.8 "a response write that makes no progress for 5 seconds closes the connection" | none (no row stalls a reader; review reads the loop) |
| K7.8 "a connection still open is closed within 5 seconds" | none (the stop flag in the read and write loops; review) |
| K7.6 "an ST-PL-12 `n`->`y` ... marks `Steel plates` `!`" (unchanged text, now true) | ms_kit_pl12_n_to_y_marks_steel (the `e` path at session.rs:3494 shares the helper; review) |
| K9 "Each catches SIGINT, SIGTERM and SIGHUP ... gives ST-KIT-14, exit 1, and no device step runs" | ms_kit_signal_unlinks_device_file (1:TERM, erase-sealed and kit-wipe) |
| K9 "a signal during a device step lets that picotool run end, and the command reports its result" | ms_kit_signal_unlinks_device_file (2:TERM/INT/HUP) |
| K9 "without E-SIT-45's check of `refugium-sitting`" | ms_kit_foreign_folder_does_not_block |
| K11 ST-KIT-05 "an empty `XDG_RUNTIME_DIR` reads `is not set`" | ms_kit_empty_runtime_is_not_set |
| K11 ST-SH-19 practice `<left>` (unchanged text, now printed) | ms_kit_practice_emulator_file_errors leg 2 |
| K11 ST-SH-30 `<none>` three practice fills (unchanged) | ms_kit_practice_emulator, file_errors leg 1, ms_kit_practice_none_fill |
| K11 ST-END-17 clause before `<device>` (unchanged) | ms_sig_term_stuck_worker_falls_back_device |
| K9.1 `<why>` list and `<error>`/`<i>` note; K9.4 top line | none (spec follows the code; unreachable from a parsed plan / clap's text) |

## 10. Build steps (one mr PR; Sonnet-proof)

1. `git -C /scratch/code/shibboleth/mnemonic-refugium worktree add --no-track -b build/kitday-followups <wt>
   origin/master`, then `git -C <wt> merge --no-ff origin/fix/kitday-followups` (the PR carries the FIX and the build).
   In `<wt>`: `bash scripts/kitday-followups-fix-gate.sh pre` must end `GATE: PASS`. On any `FAIL` line, or a merge
   conflict, STOP and report the lines; do not change a FIX text to fit.
2. RED commit: `git apply design/FIX_kitday_followups_tests.diff`. Run the seven new rows and the eight changed tests
   by exact name: exactly the 8 FAILs of section 6 (the six RED rows, file_errors, head_limits), each with the panic
   text pasted there; the other 7 PASS.
3. GREEN commit: `git apply design/FIX_kitday_followups_code.diff`; apply section 4's D, S, T, P and G edits exactly.
   Run the gate's default stages and `mutants`: GATE: PASS; then the phase-close commands. Paste counts in the commit.
4. Toolkit PR (MN1-MN3) on mnemonic-toolkit master; the gate's `manual` stage with `TOOLKIT=` its worktree. Merge it
   before the mr PR; no pin bump.
5. The PR description lists section 12's records (none is in the branch).

## 11. STOPs

A failed `pre` or a merge conflict in step 1 is a STOP. Otherwise none. No funds or safety point and no undecided product point: R1-R7 and Q2-Q3 are the architect's rulings, the only
new holder text (ST-KIT-14) is the architect's verbatim, and section 2's decisions are test, spec-cell and tooling
choices.

## 12. Records (listed here; none is in the branch)

- **WORDING_REVIEW** (`design/WORDING_REVIEW.md`, append at the end; direct-push record):
  `### Kit-day FOLLOWUPS fix (1 wording, KDF-W1; one line; Claude Opus 5.5 claude-opus-5-5, 2026-11-24)` then an empty
  line, then `- **KDF-W1** (mr-sitting K11 ST-KIT-14: kit-write, kit-wipe or erase-sealed stopped by SIGINT, SIGTERM or
  SIGHUP before picotool's first device step; \<done\> `written` (kit-write, kit-wipe) or `erased` (erase-sealed); exit
  1; source: C:agent-reports/architect-kitday-rulings-1124.md R5, design/FIX_kitday_followups.md; status: PROPOSED): >
  mr-sitting: stopped by a signal before picotool ran: the SeedHammer was not <done>`.
- **Secret list** (`C:status/secret-criticals.md`): line 393 `mr225-s1-m5-device-file-sigint` regrade N -> M (Q3) and
  close with the GREEN commit; add `mr225-s1-nits-practice-plates-nofollow` grade N, closed by the GREEN commit.
- **FOLLOWUPS** (after the merge): each of the 22 lines in section 3 gets a `closed@<GREEN sha>` line (the
  coordinator's), the six STALE lines their own closing lines; one new line, below.

  `- [ms-sit-empty-runtime-not-set] status=open grade=N kind=ux owner=none filed=2026-11-24 src=design/FIX_kitday_followups.md refs=mr225-s1-nits :: mr-sitting sit's ST-RAM-01 (sit.rs:384-391) still calls a set-but-empty XDG_RUNTIME_DIR "is not on tmpfs or ramfs" while the kit commands now say "is not set" (R7 item 4); align it by a base-spec ST-RAM-01 change.`
