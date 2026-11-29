# design/FIX_kitday_followups_texts.py -- the exact OLD -> NEW texts of design/FIX_kitday_followups.md
# section 4 (docs, spec, plan, TRACE, gate script), as data. The FIX's tables are printed from this file;
# scripts/kitday-followups-fix-gate.sh reads it (stages pre and docs). Author: Claude Opus 5.5
# (claude-opus-5-5), 2026-11-24.
#
# Each entry: (id, path, old, new). Texts are compared with every run of white space read as one space
# (a line break in the file is a space). `old` must occur exactly once before the build and not after;
# `new` must not occur before and must occur exactly once after. An `old` of None is an insertion whose
# anchor is the `new` text's own first clause (see ANCHORS): the gate then checks only `new`.

SPEC = "design/SPEC_sitting_kit_day.md"
TRACE = "design/TRACE_mr_sitting.md"
PLAN = "design/PLAN_sitting_kit_day.md"
GATE = "scripts/plan-gate-sitting-kit-day.sh"

ST_KIT_14 = "mr-sitting: stopped by a signal before picotool ran: the SeedHammer was not <done>"

# New K13 rows (5 cells: Row | Covers | Run | Expected | Catches); TRACE_mr_sitting.md gets the first 4.
NEW_ROWS = [
    (
        "ms_kit_pl12_n_to_y_marks_steel",
        "K7.6 (unit, `crates/mr-sitting/src/session/steel_tests.rs`)",
        "`plan-full.txt`, a RAM folder set (so `Steel plates` is listed), made = brought key `K` (own, 32 bytes `0xaa`); plate `SEED K` with ST-PL-12 answered `n` (its own backup, not in the steel set), every other plate `Checked` on steel, `Steel plates` done; then plate `SEED K` again with the answer `y`",
        "`SEED K` is in the steel set and owed, and `Steel plates` is marked `!`",
        "an `n` to `y` change that leaves `Steel plates` done while a plate is owed",
    ),
    (
        "ms_kit_practice_emulator_connections",
        "K7.8",
        "seam, line mode (unit, `crates/mr-sitting/src/`): `ms_kit_practice_emulator_served`'s case and seam; while the first ST-SH-30 waits, to the port Q it names: (1) one idle connection, then `GET /` on another; (2) 8 idle connections, then a ninth `GET /` (tried up to 10 times, 100 ms apart, while one is answered: the server had not yet taken all 8); (3) the 8 closed, then `GET /`",
        "(1) `HTTP/1.1 200 OK` within 2 s; (2) the ninth reads no byte and is closed (end of input or a reset) within 2 s; (3) `HTTP/1.1 200 OK` within 2 s; the run ends exit 0",
        "one connection at a time (an idle browser connection stalls the page); no bound on connections",
    ),
    (
        "ms_kit_practice_emulator_head_trickle",
        "K7.8",
        "as `ms_kit_practice_emulator_connections`, to Q: `GET / HTTP/1.1\\r\\nX: `, then 150 single bytes `a` 10 ms apart (`TCP_NODELAY`), then `\\r\\n\\r\\n`",
        "the response starts `HTTP/1.1 200 OK`",
        "a 5 s bound counted in reads (100 reads close a head sent in many small pieces after about 1 s)",
    ),
    (
        "ms_kit_practice_none_fill",
        "K7.2 step 1, K11 ST-SH-30 (TUI unit)",
        "frame: `practice one-seed`, the seam of `ms_kit_practice_emulator_served`; Enter until ST-SH-30, Enter (the write), Esc, Enter on `Seed C`, `y`, Enter at ST-SH-33 (the erase), Enter, Esc, Enter on `Steel plates`",
        "the first ST-SH-30 ends `or type none to cut no steel plate in this practice`; after the erase, ST-SH-30 holds `Press Enter when it is open, or type none to cut no more steel plates in this practice`, with neither `(mr-sitting then erases the emulator file)` nor `cut no steel plate in this practice` on the screen (the second fill, while the file may hold the payload, is `ms_kit_practice_emulator_file_errors`'s leg 1)",
        "a practice `<none>` fill keyed on \"a write has run\" alone",
    ),
    (
        "ms_kit_signal_unlinks_device_file",
        "K9, K9.3, K11 ST-KIT-14, K12a",
        "`mr-sitting erase-sealed` with the region all `0x5a` and `FAKE_PICOTOOL_SIGNAL=2:<SIG>`, for `TERM`, `INT` and `HUP`; then `FAKE_PICOTOOL_SIGNAL=1:TERM` for `erase-sealed` and for `kit-wipe`",
        "first three: exit 0, ST-KIT-10, 3 fake calls; last two: exit 1, stderr exactly ST-KIT-14 with `erased` (erase-sealed) and `written` (kit-wipe), the fake log exactly `version`; every run leaves no `refugium-device-` file in `$XDG_RUNTIME_DIR`",
        "a signal that ends the command with its device file left behind",
    ),
    (
        "ms_kit_foreign_folder_does_not_block",
        "K9 (no E-SIT-45 check), ST-KIT-05",
        "`unshare -rm sh -c` making `$XDG_RUNTIME_DIR/refugium-sitting`, bind-mounting `/usr` on it (another user's folder inside the namespace; the run fails unless its owner then differs from the caller), then `exec` of `mr-sitting erase-sealed`",
        "exit 0; stderr exactly ST-KIT-10; no `refugium-device-` file",
        "a kit command blocked by a folder it never uses",
    ),
    (
        "ms_kit_empty_runtime_is_not_set",
        "K11 ST-KIT-05",
        "`mr-sitting kit-wipe` with `XDG_RUNTIME_DIR` set to the empty string",
        "exit 2; stderr exactly `mr-sitting: no RAM-only folder was found (XDG_RUNTIME_DIR is not set): this command needs one for the file picotool reads`",
        "an empty value reported as `is not on tmpfs or ramfs`",
    ),
]

K13_LAST = "| ms_kit_help | K9.4 | `mr-sitting --help`; `mr-sitting kit-write --help` | the K9.4 lines | |"
TRACE_LAST_ROW_START = "| ms_kit_practice_emulator_wiped |"


def row5(r):
    return "| " + " | ".join(r) + " |"


def row4(r):
    return "| " + " | ".join(r[:4]) + " |"


K13_ADDED_NOTE = (
    "Rows added by the kit-day FOLLOWUPS fix (`design/FIX_kitday_followups.md`, 2026-11-24, after the build; RED "
    "state at be89efb3e): " + ", ".join("`" + r[0] + "`" for r in NEW_ROWS) + "."
)

EDITS = [
    # ---- s3-r3-m2-status-line-draft
    ("D1", SPEC,
     "Status: draft 4, 2026-11-22, pre-R0 (draft 2 folds Brian's STOP rulings, draft 3 his STOP-4 ruling, draft 4 review r1 and the I-2 ruling, draft 5 Brian's ruling on review r2's M-3; fold by Claude Opus 5.5, claude-opus-5-5).",
     "Status: draft 5, 2026-11-22, pre-R0 (draft 2 folds Brian's STOP rulings, draft 3 his STOP-4 ruling, draft 4 review r1 and the I-2 ruling, then review r2's I-1 and N-1, draft 5 Brian's ruling on review r2's M-3; drafts 2 and 3 and draft 4's review r1 fold by Claude Opus 5.5, claude-opus-5-5; draft 4's review r2 fold and draft 5 by Claude Haiku 5.5, claude-haiku-5-5); built by mr#225; amended after the build by the kit-day FOLLOWUPS fix, 2026-11-24 (`design/FIX_kitday_followups.md`)."),
    # ---- s3-r3-n1-st-sh-grammar
    ("D2", SPEC,
     "ST-SH-30's (served form) and ST-SH-33's empty answer already goes on.",
     "ST-SH-30's (served form) and ST-SH-33's empty answer already mean go on."),
    # ---- mr225-fold-k8-grammar
    ("D3", SPEC,
     "so an ST-END-04 printed while it may already carried `<device>`.",
     "so an ST-END-04 printed from then on already carries `<device>`."),
    # ---- s3-r2-m1 + mr225-s1-http-head-8192 + mr225-s1-http-head-5s (R2, R4): K7.8
    ("S1", SPEC,
     "It serves one connection at a time and prints nothing: a request head (request line and headers, to the empty line) not read whole within 5 seconds or 8,192 bytes closes the connection with no response;",
     "It serves each connection on a thread of its own, at most 8 at once (a ninth is closed at once with no response), and prints nothing: a request head (request line and headers, to the empty line) not read whole within 5 seconds of the accept, or longer than 8,192 bytes, closes the connection with no response; a response write that makes no progress for 5 seconds closes the connection;"),
    ("S2", SPEC,
     "from then on a connect to its port is refused.",
     "from then on a connect to its port is refused, and a connection still open is closed within 5 seconds."),
    # ---- mr225-s1-kit05-foreign-folder (R6): K9
    ("S3", SPEC,
     "(base §3.5's tmpfs or ramfs test; ST-KIT-05, exit 2)",
     "(base §3.5's tmpfs or ramfs test, without E-SIT-45's check of `refugium-sitting`, a folder these commands never use; ST-KIT-05, exit 2)"),
    # ---- mr225-s1-kit-device-file-sigint (R5): K9
    ("S4", SPEC,
     "and unlinked before the exit whatever the result. K5.1 runs before any device step",
     "and unlinked before the exit whatever the result. Each catches SIGINT, SIGTERM and SIGHUP from its start with a handler that only notes the signal (picotool, started with `exec`, keeps their default action, so a terminal's Ctrl-C still ends it). A signal noted when the RAM folder and K5.1 have passed and before the file is made gives ST-KIT-14, exit 1, and no device step runs; a signal during a device step lets that picotool run end, and the command reports its result as it would without the signal; a signal noted after the file is made and outside a picotool run is not acted on either. Either way the file is overwritten with zeros and unlinked before the exit. K5.1 runs before any device step"),
    # ---- mr225-s1-nits (R7 items 3 and 7): K9.1
    ("S5", SPEC,
     "(`the packer refused them: <error>`, `record <i> differs`, `<got> records, not <R>`), exit 2",
     "(`the packer refused them: <error>`, `record <i> differs`, `<got> records, not <R>`, `the digest of the records read back differs`; `<error>` is mr-codec's `SealedError` as Rust's `{:?}` prints it, e.g. `BadRecord(0)`; `<i>` counts from 0, as `BadRecord`'s does), exit 2"),
    # ---- mr225-s1-nits (R7 item 1): K9.4
    ("S6", SPEC,
     "`root`, `child`, `glossary`, `kit-write`, `kit-wipe`, `erase-sealed`\"",
     "`root`, `child`, `practice`, `glossary`, `kit-write`, `kit-wipe`, `erase-sealed`\""),
    # ---- mr225-s1-nits (R7 item 4): K11 ST-KIT-05
    ("S7", SPEC,
     "this command needs one for the file picotool reads` (exit 2) |",
     "this command needs one for the file picotool reads` (exit 2; an empty `XDG_RUNTIME_DIR` reads `is not set`) |"),
    # ---- R5: K11 ST-KIT-14 (new row after ST-KIT-13)
    ("S8", SPEC,
     "| ST-KIT-13 | E | `mr-sitting: the file <path> cannot be written: <os error>` (exit 2) |",
     "| ST-KIT-13 | E | `mr-sitting: the file <path> cannot be written: <os error>` (exit 2) |\n| ST-KIT-14 | E | `" + ST_KIT_14 + "` (`<done>`: `written` for kit-write and kit-wipe, `erased` for erase-sealed, as ST-KIT-07's; K9; exit 1) |"),
    # ---- R5: K12
    ("S9", SPEC,
     "**1** the device step failed (ST-KIT-07, ST-KIT-11, ST-KIT-12);",
     "**1** the device step failed (ST-KIT-07, ST-KIT-11, ST-KIT-12), or a signal came before it (ST-KIT-14);"),
    # ---- R5: K12a
    ("S10", SPEC,
     "that `erase` call leaves the byte at that offset `0x00`). Verbs:",
     "that `erase` call leaves the byte at that offset `0x00`); `FAKE_PICOTOOL_SIGNAL` (`<call number>:<SIG>`: that call first sends SIG, a signal name such as `TERM`, to its parent, mr-sitting, waits 0.2 s, then goes on as usual). Verbs:"),
    # ---- s3-r3-m1-tui-leg3-stop: K13 and TRACE row ms_kit_practice_emulator_not_served, leg 3
    ("S11", SPEC,
     "(3) as leg 1 in the TUI (the harness of `ms_w1t_practice_e2e_tui`), Enter at the first ST-SH-30 |",
     "(3) as leg 1 in the TUI (the harness of `ms_w1t_practice_e2e_tui`), Enter at the first ST-SH-30, then the test stops after the frame that follows the Enter (`x`, `none` and `y` are not typed) |"),
    ("T11", TRACE,
     "(3) as leg 1 in the TUI (the harness of `ms_w1t_practice_e2e_tui`), Enter at the first ST-SH-30 |",
     "(3) as leg 1 in the TUI (the harness of `ms_w1t_practice_e2e_tui`), Enter at the first ST-SH-30, then the test stops after the frame that follows the Enter (`x`, `none` and `y` are not typed) |"),
    # ---- s3-r2-n2-test-port-flake (R3): K13 and TRACE cells that named the seam's port P for a request
    ("S12", SPEC,
     "ST-END-02 with no `erase-sealed`; exit 0; a TCP connect to `127.0.0.1:P` fails with `ConnectionRefused` while ST-SH-30 waits;",
     "ST-END-02 with no `erase-sealed`; exit 0; while ST-SH-30 waits and after the run, no LISTEN row of `/proc/net/tcp` has the inode of a socket of the test's process (P itself may be another test's);"),
    ("T12", TRACE,
     "ST-END-02 with no `erase-sealed`; exit 0; a TCP connect to `127.0.0.1:P` fails with `ConnectionRefused` while ST-SH-30 waits;",
     "ST-END-02 with no `erase-sealed`; exit 0; while ST-SH-30 waits and after the run, no LISTEN row of `/proc/net/tcp` has the inode of a socket of the test's process (P itself may be another test's);"),
    ("S13", SPEC,
     "in each leg a `GET /` on P while ST-SH-08 waits gives 200 with body `<p>emu</p>`; after the session's run returns (leg 1 through End, leg 2 through ST-END-04), a TCP connect to `127.0.0.1:P` fails with `ConnectionRefused`",
     "in each leg, Q the port the first ST-SH-30 names, a `GET /` on Q while ST-SH-08 waits gives 200 with body `<p>emu</p>`; after the session's run returns (leg 1 through End, leg 2 through ST-END-04), a TCP connect to `127.0.0.1:Q` fails with `ConnectionRefused`"),
    ("T13", TRACE,
     "in each leg a `GET /` on P while ST-SH-08 waits gives 200 with body `<p>emu</p>`; after the session's run returns (leg 1 through End, leg 2 through ST-END-04), a TCP connect to `127.0.0.1:P` fails with `ConnectionRefused`",
     "in each leg, Q the port the first ST-SH-30 names, a `GET /` on Q while ST-SH-08 waits gives 200 with body `<p>emu</p>`; after the session's run returns (leg 1 through End, leg 2 through ST-END-04), a TCP connect to `127.0.0.1:Q` fails with `ConnectionRefused`"),
    ("S14", SPEC,
     "the seam port P is one the test took from a bind of `127.0.0.1:0` and closed; while ST-SH-30 waits, the test sends `GET /`, `GET /index.html`, `GET /wasm_exec.js`, `GET /emu.wasm`, `GET /refugium-emulator-<plan-id>.bin`, `GET /../index.html`, `GET /emu.wasm/`, `HEAD /` and `POST /` to `127.0.0.1:P`, one connection each",
     "the seam port P is one the test took from a bind of `127.0.0.1:0` and closed (a run whose ST-SH-30 names another port, P having been taken first, is answered to its end and run again, at most 3 runs; 3 such runs fail the row); while ST-SH-30 waits, the test sends `GET /`, `GET /index.html`, `GET /wasm_exec.js`, `GET /emu.wasm`, `GET /refugium-emulator-<plan-id>.bin`, `GET /../index.html`, `GET /emu.wasm/`, `GET /x`, `GET /?a=1`, `HEAD /` and `POST /` to `127.0.0.1:P`, one connection each"),
    ("T14", TRACE,
     "the seam port P is one the test took from a bind of `127.0.0.1:0` and closed; while ST-SH-30 waits, the test sends `GET /`, `GET /index.html`, `GET /wasm_exec.js`, `GET /emu.wasm`, `GET /refugium-emulator-<plan-id>.bin`, `GET /../index.html`, `GET /emu.wasm/`, `HEAD /` and `POST /` to `127.0.0.1:P`, one connection each",
     "the seam port P is one the test took from a bind of `127.0.0.1:0` and closed (a run whose ST-SH-30 names another port, P having been taken first, is answered to its end and run again, at most 3 runs; 3 such runs fail the row); while ST-SH-30 waits, the test sends `GET /`, `GET /index.html`, `GET /wasm_exec.js`, `GET /emu.wasm`, `GET /refugium-emulator-<plan-id>.bin`, `GET /../index.html`, `GET /emu.wasm/`, `GET /x`, `GET /?a=1`, `HEAD /` and `POST /` to `127.0.0.1:P`, one connection each"),
    ("S15", SPEC,
     "the 8 bytes; the other five: `HTTP/1.1 404 Not Found`, `Content-Length: 0`, empty body;",
     "the 8 bytes; the other seven: `HTTP/1.1 404 Not Found`, `Content-Length: 0`, empty body;"),
    ("T15", TRACE,
     "the 8 bytes; the other five: `HTTP/1.1 404 Not Found`, `Content-Length: 0`, empty body;",
     "the 8 bytes; the other seven: `HTTP/1.1 404 Not Found`, `Content-Length: 0`, empty body;"),
    ("S16", SPEC,
     "but the test holds a listener on `127.0.0.1:P` for the whole session",
     "but the test holds a listener on `127.0.0.1:P` for the whole session (P the port of the test's own bind of `127.0.0.1:0`, held from that bind)"),
    ("T16", TRACE,
     "but the test holds a listener on `127.0.0.1:P` for the whole session",
     "but the test holds a listener on `127.0.0.1:P` for the whole session (P the port of the test's own bind of `127.0.0.1:0`, held from that bind)"),
    # ---- mr225-s1-sh19-practice-left: row ms_kit_practice_emulator_file_errors gains the row end
    ("S17", SPEC,
     "(`<path>` the file's absolute path in the RAM folder), with no `exposed`; the run ends exit 0 and the RAM folder is gone",
     "(`<path>` the file's absolute path in the RAM folder), then ST-SH-19 reading, whole, `steel plates: checked on steel: \"SEED C\"; the emulator file was not erased`, with no `exposed`; the run ends exit 0 and the RAM folder is gone"),
    ("T17", TRACE,
     "(`<path>` the file's absolute path in the RAM folder), with no `exposed`; the run ends exit 0 and the RAM folder is gone",
     "(`<path>` the file's absolute path in the RAM folder), then ST-SH-19 reading, whole, `steel plates: checked on steel: \"SEED C\"; the emulator file was not erased`, with no `exposed`; the run ends exit 0 and the RAM folder is gone"),
    # ---- mr225-arch-sh30-none-test: row file_errors leg 1 pins the second fill
    ("S18", SPEC,
     "then ST-SH-30 again, no ST-SH-32 until the retry;",
     "then ST-SH-30 again, ending `, or type none to cut no more steel plates (mr-sitting then erases the emulator file)`, no ST-SH-32 until the retry;"),
    ("T18", TRACE,
     "then ST-SH-30 again, no ST-SH-32 until the retry;",
     "then ST-SH-30 again, ending `, or type none to cut no more steel plates (mr-sitting then erases the emulator file)`, no ST-SH-32 until the retry;"),
    # ---- mr225-fold-end17-check-order-test: row ms_sig_term_stuck_worker_falls_back_device
    ("S19", SPEC,
     "the inner test with a hand-back registered, `Check::Passed` and `wipe::register_device(true)` | exit 1; the last stderr line is ST-END-17 ending `anything else; the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed, then destroy the plates password paper.` and the rest of ST-END-04's `<device>` |",
     "the inner test with a hand-back registered, `Check::Passed` and `wipe::register_device(true)`; then with `Check::NotRun`, then with `Check::Failed`, each with `wipe::register_device(true)` | exit 1; the last stderr line is ST-END-17 ending `anything else; the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed, then destroy the plates password paper.` and the rest of ST-END-04's `<device>`; with `Check::NotRun` and `Check::Failed`, ST-END-17's check clause (`; the phone wallet check was not run: …` and `; the wallet check failed: …`) comes after `anything else` and before `<device>` |"),
    ("T19", TRACE,
     "the inner test with a hand-back registered, `Check::Passed` and `wipe::register_device(true)` | exit 1; the last stderr line is ST-END-17 ending `anything else; the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed, then destroy the plates password paper.` and the rest of ST-END-04's `<device>` |",
     "the inner test with a hand-back registered, `Check::Passed` and `wipe::register_device(true)`; then with `Check::NotRun`, then with `Check::Failed`, each with `wipe::register_device(true)` | exit 1; the last stderr line is ST-END-17 ending `anything else; the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed, then destroy the plates password paper.` and the rest of ST-END-04's `<device>`; with `Check::NotRun` and `Check::Failed`, ST-END-17's check clause (`; the phone wallet check was not run: …` and `; the wallet check failed: …`) comes after `anything else` and before `<device>` |"),
    # ---- new K13 rows (after ms_kit_help) and the note after the table; TRACE rows after ms_kit_practice_emulator_wiped
    ("S20", SPEC,
     K13_LAST,
     K13_LAST + "\n" + "\n".join(row5(r) for r in NEW_ROWS) + "\n\n" + K13_ADDED_NOTE),
    # T20 is an append after the TRACE file's last row (the gate checks each NEW row once).
    ("T20", TRACE, None, "\n".join(row4(r) for r in NEW_ROWS)),
    # ---- kitday-r3-m1: the plan's final-mode prose
    ("P1", PLAN,
     "the trace scripts and their self-tests, `ci/repro/vendor-freshness.sh`; with `TOOLKIT_REPO` set,",
     "the trace scripts and their self-tests; with `TOOLKIT_REPO` set,"),
    # ---- kitday-r3-n3: the gate's re-run of itself
    ("G1", GATE,
     "bash \"$0\" green G7",
     "bash \"$root/scripts/plan-gate-sitting-kit-day.sh\" green G7"),
    # ---- mr225-s2-m3: the gate's header
    ("G2", GATE,
     "#   (default mode; SKIP_PICOTOOL=1 skips its picotool leg).\n#",
     "#   (default mode; SKIP_PICOTOOL=1 skips its picotool leg).\n#   The plan mode is valid only before the build: the spec and plan counts it checks moved with the build (at mr#225's head it fails 10 checks).\n#"),
]

# Toolkit manual lockstep (mnemonic-toolkit docs/manual/src/40-cli-reference/46-mr-sitting.md, FIX section 7):
# (id, old, new, count of `new` after the edit). MN2 is inserted three times (positions in the FIX).
MANUAL = [
    ("MN1",
     "It needs a RAM-only folder (`$XDG_RUNTIME_DIR` on tmpfs or ramfs) for the one file picotool reads, `refugium-device-<pid>.bin`, which it unlinks before it exits.",
     "It needs a RAM-only folder (`$XDG_RUNTIME_DIR` on tmpfs or ramfs; an empty value counts as not set; the `refugium-sitting` folder `sit` makes in it is not checked) for the one file picotool reads, `refugium-device-<pid>.bin`, which it overwrites with zeros and unlinks before it exits, also when a signal stops it. A signal (Ctrl-C, SIGTERM, SIGHUP) that comes before the device file is made stops the command there once its checks pass (ST-KIT-14, exit 1; a Ctrl-C while `picotool version` runs ends that run, and ST-KIT-09 says so); Ctrl-C in its terminal during a device step also ends picotool, and that step is reported as failed (ST-KIT-07); a signal sent to mr-sitting alone lets the step end, and the command reports its result.",
     1),
    ("MN2",
     None,
     "**ST-KIT-14:**\n\n> mr-sitting: stopped by a signal before picotool ran: the SeedHammer was not \\<done\\>",
     3),
    ("MN3",
     "`kit-write`, `kit-wipe`, `erase-sealed`: the device step failed (ST-KIT-07, ST-KIT-11, ST-KIT-12). |",
     "`kit-write`, `kit-wipe`, `erase-sealed`: the device step failed (ST-KIT-07, ST-KIT-11, ST-KIT-12), or a signal came before it (ST-KIT-14). |",
     1),
]
