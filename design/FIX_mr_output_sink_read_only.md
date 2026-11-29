# FIX: `mr` exits 1 with "cannot write the output" when stdout cannot be written (FOLLOWUPS `mr-output-sink-read-only-stdout`)

Base: `origin/master` e11223395d9302a7e0d79ddd10da53360b10ac3b. Source of every decision:
coordinator `agent-reports/architect-output-sink-read-only-stdout.md` (Q1 the rule, Q3 the mr
entry); the landed siblings are mnemonic-secret aa25f960 (`crates/ms-cli/src/sink.rs`,
`tests/output_errors.rs`, `design/FIX_ms_output_sink.md`), and the mk and md folds of the same
ruling. Nothing here is decided by this document: where the ruling and the siblings are silent
it says so (section 14).

## 0. Items

1. `mr --version 1</dev/null`, `mr --help 1</dev/null` and every verb that prints to stdout
   (`mr procedure 1</dev/null`) exit 0 with the output lost and nothing on stderr, because
   `Sink::stdout` (`crates/mr-cli/src/out.rs`) writes through `std::io::stdout()`, whose `write`
   turns EBADF into a success (std `io/stdio.rs` `handle_ebadf`). The same holds for a stdout
   opened with Linux's access mode 3. The toolkit manual says the opposite (section 9).
2. After the fix those runs exit 1 and print `mr: cannot write the output: Bad file descriptor
   (os error 9)` as the last stderr line; every other case keeps its behaviour (section 1).

## 1. What the holder sees

The rule (ruled, not re-derived): a closed reader (EPIPE, `ErrorKind::BrokenPipe`) keeps the
verb's own code. Any other stdout write error, a stdout that cannot be written included,
prints `mr: cannot write the output: <e>` on stderr, and a success code (0, or `repair`'s
corrected code) becomes 1; a failing code is kept. This is what `main` already does for
`/dev/full` (`out::WRITE_ERROR`); the fix only makes a read-only stdout reach it. The `<e>` text
is the one ms prints in its rows: `Bad file descriptor (os error 9)`.

The probe: once, `cfg(unix)`, `fcntl(1, F_GETFL)`, at the first stdout write (`--help` and
`--version` write through the same `Sink::stdout`, so no separate clap branch is needed in mr);
the stdout is unwritable when the call succeeds and `!matches!(fl & libc::O_ACCMODE,
libc::O_WRONLY | libc::O_RDWR)` (access mode 3 included; `== O_RDONLY` would miss it, plant P2).
`fl >= 0` is also required, as ms's landed probe has it: a closed fd 1 would give `fl == -1`,
whose `& O_ACCMODE` is 3, and the manual's sentence "a stdout closed outright (`>&-`) behaves as
`> /dev/null`" must stay true. On Linux the guard is never reached by `>&-`: std reopens a closed
fd 1 as `/dev/null` (read-write) before `main` runs, which is why `mr procedure >&-` exits 0 with
or without the guard (plant P4, section 7). EBADF stays a write error at the first stdout write:
the probe makes the sink produce it.

| case | on the base (exit, last stderr line) | with the fix |
|---|---|---|
| closed reader (`mr procedure \| head -c1`) | 0, none | unchanged: 0, none |
| `>/dev/full` (a verb, `--help`, `--version`) | 1, `mr: cannot write the output: No space left on device (os error 28)` | unchanged |
| `1</dev/null` (read-only) | 0, none (output lost) | 1, `mr: cannot write the output: Bad file descriptor (os error 9)` |
| access mode 3 (`open("/dev/null", O_ACCMODE)` as fd 1) | 0, none (output lost) | 1, the same line |
| read-write stdout (`1<>file`, a terminal) | 0, the output kept | unchanged: 0, the output kept |
| a verb already failing (`mr procedure no-such-page 1</dev/null`) | 2, `mr: no procedure page is named "no-such-page": ...` | unchanged: 2, no `cannot write` line (it wrote nothing to stdout) |
| a verb that writes nothing to stdout (`mr vectors --out DIR 1</dev/null`) | 0, none | unchanged |
| `--help`, `--version` on `1</dev/null` | 0, none | 1, the `Bad file descriptor` line |
| `--help`, `--version` on `>/dev/full`, on a closed reader, on a read-write stdout | 1 with the os error 28 line; 0; 0 | unchanged |
| a closed stdout (`>&-`) | 0, none | unchanged: 0, none |
| not unix (Windows) | unchanged: std swallows only an invalid handle, a read-only handle's error already reaches the sink | unchanged: the probe is `None` |

The case script and its output on each build are run by the gate; the outputs below are what
it printed, and the gate compares them exactly (a failing verb that has already written to
stdout keeps its code by `main`'s existing `else code` arm, which this fix does not touch; no
mr verb is known to write a line and then fail, so no row exists for it).

<!-- gate:cases -->
```sh
# usage: cases.sh PATH-TO-mr ; prints "case | exit | last stderr line"
M=$1; T=$(mktemp -d -p /scratch/cache); 
run() { name=$1; shift; err=$("$@" 2>&1 >/dev/null | tail -1); }
c() { # name, then a shell snippet using $M and $T
  n=$1; shift; out=$( (eval "$@") 2>$T/err; echo "rc=$?" ); printf '%s | %s | %s\n' "$n" "${out##*rc=}" "$(tail -1 $T/err)"; }
c 'procedure | head -c1 (closed reader)' '$M procedure | head -c1 >/dev/null; exit ${PIPESTATUS[0]}'
c 'procedure >/dev/full' '$M procedure >/dev/full'
c 'procedure 1</dev/null' '$M procedure 1</dev/null'
c '--help 1</dev/null' '$M --help 1</dev/null'
c '--version 1</dev/null' '$M --version 1</dev/null'
c '--version >/dev/full' '$M --version >/dev/full'
c '--version >/dev/null' '$M --version >/dev/null'
c 'procedure 1<>file (read-write)' '$M procedure 1<>$T/rw; test -s $T/rw'
c 'procedure no-such-page 1</dev/null' '$M procedure no-such-page 1</dev/null'
c 'procedure >&-' '$M procedure >&-'
c 'vectors --out DIR 1</dev/null' '$M vectors --out $T/v 1</dev/null'
c 'access mode 3: procedure' 'python3 -I -c "import os,sys;fd=os.open(\"/dev/null\",3);os.dup2(fd,1);os.execv(sys.argv[1],[sys.argv[1],\"procedure\"])" $M'
rm -r "$T"
```

On the base build:

<!-- gate:cases-base -->
```text
procedure | head -c1 (closed reader) | 0 | 
procedure >/dev/full | 1 | mr: cannot write the output: No space left on device (os error 28)
procedure 1</dev/null | 0 | 
--help 1</dev/null | 0 | 
--version 1</dev/null | 0 | 
--version >/dev/full | 1 | mr: cannot write the output: No space left on device (os error 28)
--version >/dev/null | 0 | 
procedure 1<>file (read-write) | 0 | 
procedure no-such-page 1</dev/null | 2 | mr: no procedure page is named "no-such-page": run `mr procedure` for the list
procedure >&- | 0 | 
vectors --out DIR 1</dev/null | 0 | 
access mode 3: procedure | 0 |
```

On the fixed build:

<!-- gate:cases-fixed -->
```text
procedure | head -c1 (closed reader) | 0 | 
procedure >/dev/full | 1 | mr: cannot write the output: No space left on device (os error 28)
procedure 1</dev/null | 1 | mr: cannot write the output: Bad file descriptor (os error 9)
--help 1</dev/null | 1 | mr: cannot write the output: Bad file descriptor (os error 9)
--version 1</dev/null | 1 | mr: cannot write the output: Bad file descriptor (os error 9)
--version >/dev/full | 1 | mr: cannot write the output: No space left on device (os error 28)
--version >/dev/null | 0 | 
procedure 1<>file (read-write) | 0 | 
procedure no-such-page 1</dev/null | 2 | mr: no procedure page is named "no-such-page": run `mr procedure` for the list
procedure >&- | 0 | 
vectors --out DIR 1</dev/null | 0 | 
access mode 3: procedure | 1 | mr: cannot write the output: Bad file descriptor (os error 9)
```

## 2. Spec delta

None. `design/SPEC_refugium_mr1.md` L27391-27393 already says "A closed pipe (`mr decode ... |
head -1`) ends the output quietly with the verb's own exit code; any other stdout write error
prints \"mr: cannot write the output: <error>\" and turns an exit 0, or `repair`'s 5, into 1."
The code did not meet it for a read-only stdout; the fix does.

## 3. Code delta

`Sink::raw` asks `unwritable()` before a stdout write; if it answers, the error is EBADF
(`io::Error::from_raw_os_error(libc::EBADF)`, so its text is `Bad file descriptor (os error 9)`)
and the existing error arm closes the sink and records it in `WRITE_ERROR` (a `BrokenPipe` is not
recorded; EBADF is not one). `main` then prints the line and turns a success into 1 as it does
for `/dev/full`. `libc` is already a unix dependency of `mr-cli` (`Cargo.toml` L37), and
`out.rs` is the one file the single-writer source scan lets name a stream; the scan keeps
banning `libc` in `out.rs` except the probe's three exact texts, anchored as `OUT_ONLY` the way
`export.rs`'s are as `EXPORT_ONLY` (section 4, `changed` blocks). The TRACE row names
the three new rows.

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-cli/src/out.rs b/crates/mr-cli/src/out.rs
index bf39adfa..89cea80d 100644
--- a/crates/mr-cli/src/out.rs
+++ b/crates/mr-cli/src/out.rs
@@ -58,13 +58,16 @@ impl Sink {
         if self.closed {
             return;
         }
-        let r = self.out.write_all(t.as_bytes()).and_then(|()| {
-            if self.stdout {
-                self.out.flush()
-            } else {
-                Ok(())
-            }
-        });
+        let r = match unwritable().filter(|_| self.stdout) {
+            Some(e) => Err(e),
+            None => self.out.write_all(t.as_bytes()).and_then(|()| {
+                if self.stdout {
+                    self.out.flush()
+                } else {
+                    Ok(())
+                }
+            }),
+        };
         if let Err(e) = r {
             self.closed = true;
             if self.stdout && e.kind() != std::io::ErrorKind::BrokenPipe {
@@ -92,6 +95,32 @@ impl Sink {
     }
 }
 
+/// std's stdout reports EBADF as a successful write, so a stdout that cannot
+/// write (opened read-only, `1</dev/null`, or with Linux's access mode 3)
+/// would lose the output and exit 0. Checked once, at the first stdout write
+/// (clap's `--help` and `--version` go through [`Sink::stdout`] too): then
+/// EBADF is the write error, kept in [`WRITE_ERROR`] like any other. A run
+/// that writes nothing to stdout is not touched, and a closed stdout (`>&-`)
+/// is not flagged. Not unix: `None`.
+fn unwritable() -> Option<std::io::Error> {
+    #[cfg(unix)]
+    {
+        static RO: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
+        let ro = *RO.get_or_init(|| {
+            // SAFETY: fcntl(F_GETFL) takes no pointer; a bad fd returns -1.
+            let fl = unsafe { libc::fcntl(1, libc::F_GETFL) };
+            fl >= 0 && !matches!(fl & libc::O_ACCMODE, libc::O_WRONLY | libc::O_RDWR)
+        });
+        ro.then(|| std::io::Error::from_raw_os_error(libc::EBADF))
+    }
+    // Windows: std turns only an invalid handle into a success, so a
+    // read-only handle's error reaches the sink as written.
+    #[cfg(not(unix))]
+    {
+        None
+    }
+}
+
 /// Whether stdout is a terminal (errata E52, review r1 N-2: a missing-seat
 /// line printed on stdout is not repeated on stderr then).
 pub fn stdout_is_terminal() -> bool {
diff --git a/design/TRACE_mr_v0_1.md b/design/TRACE_mr_v0_1.md
index 829f9a94..8e8e0a5a 100644
--- a/design/TRACE_mr_v0_1.md
+++ b/design/TRACE_mr_v0_1.md
@@ -2128,6 +2128,7 @@ last three rows (M10b) confirm the E44 fold merged from master.
 | — | — | — | (review M11 r2 N-I-1, N-m-1; E45) a card argument without the `mr1` prefix is never echoed: an ms1, mk1 or md1 string or a comma-joined phrase is refused by member, address and current (exit 2) and by verify, decode, units and repair (nonzero), naming only what it looks like; only a bare integer is quoted (the named-flags hint), and `units` may quote a template it cannot parse | P | M11 | m11_fold_card_arg_never_echoed |  |
 | — | — | — | (review M11 r2 N-m-1; E45) clap's own errors never echo seed material: a phrase, a comma-joined phrase or an ms1 string with the verb forgotten, or as a flag value, exits 2 with the value replaced by what it looks like | P | M11 | m11_fold_clap_error_never_echoes_seed |  |
 | — | — | — | (review M11 r2 N-I-2; E45) a stdout write error other than a closed pipe (`/dev/full`), from a verb or `--help`, exits 1 with "mr: cannot write the output: …", never 0; skipped where `/dev/full` does not exist | A | M11 | m11_fold_write_error_exits_nonzero |  |
+| §3 | L27392 | "any other stdout write error prints \"mr: cannot write the output: <error>\" and turns an exit 0" | (FIX_mr_output_sink_read_only) a stdout opened read-only (`1</dev/null`) or with access mode 3: `mr procedure`, `mr --help` and `mr --version` exit 1 with the last stderr line exactly "mr: cannot write the output: Bad file descriptor (os error 9)"; `mr vectors --out DIR` on a read-only stdout exits 0 with no such line, `mr procedure no-such-page` keeps 2; a read-write stdout keeps the output and exits 0 | P | XROS | read_only_stdout_exits_1_with_the_line, no_access_mode_stdout_exits_1_with_the_line, read_write_stdout_keeps_the_output_and_exits_0 | |
 | — | — | — | (review M11 r3 N3-m-1; E45) the usage-error scrub replaces only the user's own seed-looking values, as whole quoted tokens: the Usage line of member, address, current, verify, repair and upgrade names the verb, and `--network sign`'s error still lists `signet` | O | M11 | m11_fold_clap_scrub_keeps_verbs_and_values |  |
 | — | — | — | (review M11 r3 N3-m-2; E45) `units` never quotes an extended private key, a WIF or base58 key, hex of 32 or more digits, or seed words joined by any punctuation, bare or inside a template: it names the kind, "not echoed"; a fragment name is still quoted | P | M11 | m11_fold_units_never_quotes_secret |  |
 | — | — | — | (review M11 r3 N3-m-3; E45) a phrase given as `--seed-language`'s `<lang>` part is not echoed by the usage error | P | M11 | m11_fold_seed_language_value_not_echoed |  |
```

## 4. New rows and changed rows

Three rows in a new file `crates/mr-cli/tests/output_errors.rs` (Linux only, as the ms file
is), installed in `crates/mr-cli/tests/all.rs` in sorted order, before `p13s_items`. The rows
take the suite's naming, so each is `output_errors::<row>`.

<!-- gate:diff tests -->
```diff
diff --git a/crates/mr-cli/tests/all.rs b/crates/mr-cli/tests/all.rs
index dd36b884..238ac858 100644
--- a/crates/mr-cli/tests/all.rs
+++ b/crates/mr-cli/tests/all.rs
@@ -280,6 +280,8 @@ mod m13b_upgrade_seating;
 mod m15_offline;
 #[path = "m1_cli.rs"]
 mod m1_cli;
+#[path = "output_errors.rs"]
+mod output_errors;
 #[path = "p13s_items.rs"]
 mod p13s_items;
 #[path = "pe_items.rs"]
diff --git a/crates/mr-cli/tests/output_errors.rs b/crates/mr-cli/tests/output_errors.rs
new file mode 100644
index 00000000..858445ed
--- /dev/null
+++ b/crates/mr-cli/tests/output_errors.rs
@@ -0,0 +1,90 @@
+//! A stdout that cannot be written (opened read-only, `1</dev/null`, or with
+//! Linux's access mode 3) fails the run like any other write error: "mr:
+//! cannot write the output: <error>" on stderr, exit 1 (FOLLOWUPS
+//! `mr-output-sink-read-only-stdout`; the rule of ms, mk and md). std's
+//! stdout reports EBADF as a successful write, so without the probe in
+//! `src/out.rs` the output is lost and the run exits 0.
+#![cfg(target_os = "linux")]
+
+use std::os::fd::{FromRawFd, OwnedFd};
+use std::process::{Command, Output, Stdio};
+
+const BADF: &str = "mr: cannot write the output: Bad file descriptor (os error 9)";
+
+fn mr() -> Command {
+    Command::new(env!("CARGO_BIN_EXE_mr"))
+}
+
+fn on_read_only(a: &[&str]) -> Output {
+    let ro = std::fs::File::open("/dev/null").unwrap();
+    mr().args(a)
+        .stdout(Stdio::from(ro))
+        .stderr(Stdio::piped())
+        .output()
+        .unwrap()
+}
+
+/// std's stdout reports EBADF as a successful write, so a stdout opened
+/// read-only (`mr procedure 1</dev/null`) lost the output and exited 0.
+#[test]
+fn read_only_stdout_exits_1_with_the_line() {
+    for a in [&["procedure"][..], &["--help"], &["--version"]] {
+        let o = on_read_only(a);
+        let err = String::from_utf8_lossy(&o.stderr);
+        assert_eq!(o.status.code(), Some(1), "{a:?}: {err}");
+        assert_eq!(err.lines().last(), Some(BADF), "{a:?}: {err}");
+    }
+    // A run that writes nothing to stdout keeps its code and prints no line:
+    // a verb that writes its files, and a verb that fails.
+    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("output_errors_ro");
+    let _ = std::fs::remove_dir_all(&dir);
+    let o = on_read_only(&["vectors", "--out", dir.to_str().unwrap()]);
+    let err = String::from_utf8_lossy(&o.stderr);
+    assert_eq!(o.status.code(), Some(0), "{err}");
+    assert!(!err.contains("cannot write"), "{err}");
+    let o = on_read_only(&["procedure", "no-such-page"]);
+    let err = String::from_utf8_lossy(&o.stderr);
+    assert_eq!(o.status.code(), Some(2), "{err}");
+    assert!(!err.contains("cannot write"), "{err}");
+}
+
+/// Linux accepts access mode 3 (`O_WRONLY | O_RDWR`): the fd can neither read
+/// nor write, and a write gets EBADF, which std reports as a success.
+#[test]
+fn no_access_mode_stdout_exits_1_with_the_line() {
+    let fd = unsafe { libc::open(c"/dev/null".as_ptr(), libc::O_ACCMODE) };
+    assert!(fd >= 0);
+    let o = mr()
+        .arg("procedure")
+        .stdout(Stdio::from(unsafe { OwnedFd::from_raw_fd(fd) }))
+        .stderr(Stdio::piped())
+        .output()
+        .unwrap();
+    let err = String::from_utf8_lossy(&o.stderr);
+    assert_eq!(o.status.code(), Some(1), "{err}");
+    assert_eq!(err.lines().last(), Some(BADF), "{err}");
+}
+
+/// A stdout opened read-write (a terminal, `1<>file`) is writable: the probe
+/// must not treat it as read-only.
+#[test]
+fn read_write_stdout_keeps_the_output_and_exits_0() {
+    let p = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("output_errors_rw");
+    let rw = std::fs::OpenOptions::new()
+        .read(true)
+        .write(true)
+        .create(true)
+        .truncate(true)
+        .open(&p)
+        .unwrap();
+    let o = mr()
+        .arg("procedure")
+        .stdout(Stdio::from(rw))
+        .stderr(Stdio::piped())
+        .output()
+        .unwrap();
+    let err = String::from_utf8_lossy(&o.stderr);
+    assert_eq!(o.status.code(), Some(0), "{err}");
+    assert!(!err.contains("cannot write"), "{err}");
+    assert!(std::fs::metadata(&p).unwrap().len() > 0, "output lost");
+}
```

Two edits of the existing `m13a_fold_r5.rs` single-writer scan (section 6): the first anchors
the probe's three texts in `out.rs` (`OUT_ONLY`, each asserted found once and taken out, as
`EXPORT_ONLY` is in `export.rs`), so any other `libc` in `out.rs` stays a hit; the second makes
the scan's self-check row give `out.rs` texts those anchors and adds the new cases.

<!-- gate:diff changed -->
```diff
--- a/crates/mr-cli/tests/m13a_fold_r5.rs
+++ b/crates/mr-cli/tests/m13a_fold_r5.rs
@@ -661,6 +661,16 @@ const EXPORT_ONLY: &[&str] = &[
     "std::process::Command::new(\"cat\")",
 ];
 
+/// `out.rs`'s stdout probe (FIX_mr_output_sink_read_only), and only there:
+/// `fcntl(1, F_GETFL)` reads fd 1's access mode and writes nothing, and
+/// EBADF is the error the sink records. Each entry is the exact text, found
+/// once in `out.rs`; any other `libc` in `out.rs` is still a hit.
+const OUT_ONLY: &[&str] = &[
+    "unsafe{libc::fcntl(1,libc::F_GETFL)}",
+    "fl>=0&&!matches!(fl&libc::O_ACCMODE,libc::O_WRONLY|libc::O_RDWR)",
+    "std::io::Error::from_raw_os_error(libc::EBADF)",
+];
+
 /// The spellings the scan must flag, kept here as a second, independent
 /// list (review r3 M-4): `m13a_fold_r5_single_writer_scan_bites` checks
 /// each one against [`scan_hits`], so an entry dropped from [`BANNED`] is
@@ -733,8 +743,9 @@ const MUST_FLAG: &[&str] = &[
 /// whitespace removed, and the three spellings that reach the writer
 /// (`Sink::stdout()`, `Sink::stderr()`) or ask clap which stream an error
 /// belongs to (`use_stderr()`) taken out, so any other `stdout()` or
-/// `stderr()` is a hit. In `export.rs` each [`EXPORT_ONLY`] anchor is
-/// asserted found exactly once and then taken out.
+/// `stderr()` is a hit. In `export.rs` each [`EXPORT_ONLY`] anchor, and in
+/// `out.rs` each [`OUT_ONLY`] anchor, is asserted found exactly once and
+/// then taken out.
 fn scan_code(name: &str, t: &str) -> String {
     let kept: Vec<&str> = t
         .lines()
@@ -750,11 +761,18 @@ fn scan_code(name: &str, t: &str) -> String {
             c = c.replace(e, "");
         }
     }
+    if name == "out.rs" {
+        for e in OUT_ONLY {
+            assert_eq!(c.matches(e).count(), 1, "out.rs: {e}");
+            c = c.replace(e, "");
+        }
+    }
     c
 }
 
 /// Each banned spelling a file names, as `<file>: <spelling>`.
-/// `out.rs` may name the streams and macros, not `libc`, a `/dev/` or a
+/// `out.rs` may name the streams and macros and its [`OUT_ONLY`] probe,
+/// not any other `libc`, a `/dev/` or a
 /// `/proc/` path; `noecho.rs` sets the terminal's echo on stdin's
 /// descriptor or console handle (termios, `GetStdHandle`) and writes
 /// nothing: its exceptions are `libc`, `windows_sys` and `GetStdHandle`
```

<!-- gate:diff changed -->
```diff
--- a/crates/mr-cli/tests/m13a_fold_r5.rs
+++ b/crates/mr-cli/tests/m13a_fold_r5.rs
@@ -923,15 +923,27 @@ fn m13a_fold_r5_single_writer_scan_bites() {
             "export.rs's anchor {e} exempts member.rs"
         );
     }
+    for e in OUT_ONLY {
+        assert!(
+            !scan_hits(&file("member.rs", e)).is_empty(),
+            "out.rs's anchor {e} exempts member.rs"
+        );
+    }
     let flagged = |name: &str, text: &str, b: &str| {
-        let hits = scan_hits(&file(name, text));
+        // `out.rs` carries its probe's anchors, as the real file does.
+        let text = if name == "out.rs" {
+            format!("{}{text}", OUT_ONLY.concat())
+        } else {
+            text.to_owned()
+        };
+        let hits = scan_hits(&file(name, &text));
         assert!(
             hits.contains(&format!("{name}: {b}")),
             "{name}: {b} not flagged in {text:?}: {hits:?}"
         );
     };
-    // `out.rs` may name the streams and macros, not a descriptor namespace
-    // or `libc`.
+    // `out.rs` may name the streams and macros and its probe's anchors, not a
+    // descriptor namespace or any other `libc`.
     for (text, b) in [
         ("let _ = \"/proc/self/fd/1\";", "/proc/"),
         ("let _ = \"/dev/stdout\";", "/dev/std"),
@@ -939,11 +951,16 @@ fn m13a_fold_r5_single_writer_scan_bites() {
         ("let _ = \"/dev/tty\";", "/dev/tty"),
         ("let _ = libc::write(1, p, 1);", "libc::"),
         ("let _ = libc::write(1, p, 1);", "libc::write"),
+        ("let _ = libc::dup(1);", "libc::"),
+        ("let _ = libc::fcntl(1, libc::F_DUPFD, 3);", "libc::"),
+        ("let _ = libc::fcntl(1, libc::F_SETFL, 0);", "libc::"),
     ] {
         flagged("out.rs", text, b);
     }
-    assert!(scan_hits(&file("out.rs", "let _ = std::io::stdout();")).is_empty());
-    assert!(scan_hits(&file("out.rs", "println!(\"x\");")).is_empty());
+    let out_rs = |t: &str| file("out.rs", &format!("{}{t}", OUT_ONLY.concat()));
+    assert!(scan_hits(&out_rs("")).is_empty());
+    assert!(scan_hits(&out_rs("let _ = std::io::stdout();")).is_empty());
+    assert!(scan_hits(&out_rs("println!(\"x\");")).is_empty());
     // `noecho.rs` names only the terminal-mode calls: `libc::`, `libc`,
     // `GetStdHandle` and `windows_sys` are its exceptions; a macro, a
     // descriptor namespace, a standard-stream handle or a write call is a
```

## 5. RED rows

Each command is run as printed by the gate on the base with the tests blocks applied. The first
two fail for the stated reason (the run exits 0 where the row wants 1); the third passes on the
base and guards the fix (it fails under plant P3). With the code blocks applied all three
print `1 test run: 1 passed`.

### R1 `read_only_stdout_exits_1_with_the_line` (item 1: the verb, `--help`, `--version`)

<!-- gate:red read_only -->
```sh
cargo nextest run --locked -j 8 -E 'test(/(^|::)read_only_stdout_exits_1_with_the_line$/)'
```

<!-- gate:expect read_only -->
```text
thread 'output_errors::read_only_stdout_exits_1_with_the_line' panicked at crates/mr-cli/tests/output_errors.rs:34:9:
left: Some(0)
right: Some(1)
```

### R2 `no_access_mode_stdout_exits_1_with_the_line` (item 1: access mode 3)

<!-- gate:red no_access_mode -->
```sh
cargo nextest run --locked -j 8 -E 'test(/(^|::)no_access_mode_stdout_exits_1_with_the_line$/)'
```

<!-- gate:expect no_access_mode -->
```text
thread 'output_errors::no_access_mode_stdout_exits_1_with_the_line' panicked at crates/mr-cli/tests/output_errors.rs:64:5:
left: Some(0)
right: Some(1)
```

### G1 `read_write_stdout_keeps_the_output_and_exits_0` (guard)

<!-- gate:guard read_write -->
```sh
cargo nextest run --locked -j 8 -E 'test(/(^|::)read_write_stdout_keeps_the_output_and_exits_0$/)'
```

## 6. Tests that change

Found by a RED run of the whole `mr-cli` suite with the code block applied and no `changed`
block (the gate's suite stage (a)): one row fails.

- `m13a_fold_r5::m13a_fold_r5_single_writer_source_scan` fails under the code alone: `a write
  outside out.rs: ["out.rs: libc", "out.rs: libc::"]`. The scan bans `libc` in every file but
  `noecho.rs`; the probe is the first use of `libc` in `out.rs`. The first `changed` block
  anchors the probe's three texts (`OUT_ONLY`), each asserted found exactly once in `out.rs` and
  taken out before the ban is checked; any other `libc` there (`libc::dup(1)`, `libc::write`, a
  second `fcntl(1, F_GETFL)`) stays a hit.
- `m13a_fold_r5::m13a_fold_r5_single_writer_scan_bites` fails once the first `changed` block is
  applied (the gate's suite stage (m)): its `out.rs` texts lack the anchors, so `scan_code`'s
  count assertion fails (`out.rs: unsafe{libc::fcntl(1,libc::F_GETFL)}`). The second `changed`
  block puts the anchors in front of each `out.rs` text, keeps every existing entry, adds
  `libc::dup(1)`, `libc::fcntl(1, libc::F_DUPFD, 3)` and `libc::fcntl(1, libc::F_SETFL, 0)` as
  hits in `out.rs`, asserts the anchors alone are not, and that each anchor is a hit in
  `member.rs`.

With every block applied the suite stage (b) shows no failing test.

## 7. Tests can fail (planted faults)

Each plant is a diff against the fixed `out.rs`, applied by the gate on the tree with the tests
and code blocks; the named row must then fail (`1 test run: 0 passed, 1 failed`).

| plant | change | row that fails |
|---|---|---|
| P1 | the probe removed: `unwritable()` answers `None` always | `read_only_stdout_exits_1_with_the_line` |
| P2 | the probe as `== O_RDONLY` | `no_access_mode_stdout_exits_1_with_the_line` |
| P3 | the probe also flagging `O_RDWR` | `read_write_stdout_keeps_the_output_and_exits_0` |
| P4 | `fl >= 0 &&` dropped | none (survives, see below) |

P4 was run by hand (not by the gate, which demands that each plant fails): with the guard
dropped, the three rows pass (`3 tests run: 3 passed`) and `mr procedure >&-` still exits 0.
It is an equivalent mutant on every target mr is built for (Linux glibc and musl, macOS; Windows
has no probe): std 1.85.0 `library/std/src/sys/pal/unix/mod.rs` L46 calls
`sanitize_standard_fds` (L70-158), which reopens a closed fd 0, 1 or 2 as `/dev/null` read-write
before `main`, so `fcntl(1, F_GETFL)` never returns -1 and no row can kill it. The two differ
only on the unix targets that skip the reopening (L130-139: emscripten, fuchsia, vxworks, l4re,
horizon, vita), where a closed fd 1 gives -1, `-1 & O_ACCMODE` is 3, and without the guard
`mr procedure >&-` would exit 1, against the manual's "behaves as `> /dev/null`". The guard is
kept; P4 is not a gate plant and gets no row (P-2, ruled).

<!-- gate:plant P1 read_only_stdout_exits_1_with_the_line -->
```diff
--- a/crates/mr-cli/src/out.rs
+++ b/crates/mr-cli/src/out.rs
@@ -111,7 +111,8 @@
             let fl = unsafe { libc::fcntl(1, libc::F_GETFL) };
             fl >= 0 && !matches!(fl & libc::O_ACCMODE, libc::O_WRONLY | libc::O_RDWR)
         });
-        ro.then(|| std::io::Error::from_raw_os_error(libc::EBADF))
+        let _ = ro;
+        None
     }
     // Windows: std turns only an invalid handle into a success, so a
     // read-only handle's error reaches the sink as written.
```

<!-- gate:plant P2 no_access_mode_stdout_exits_1_with_the_line -->
```diff
--- a/crates/mr-cli/src/out.rs
+++ b/crates/mr-cli/src/out.rs
@@ -109,7 +109,7 @@
         let ro = *RO.get_or_init(|| {
             // SAFETY: fcntl(F_GETFL) takes no pointer; a bad fd returns -1.
             let fl = unsafe { libc::fcntl(1, libc::F_GETFL) };
-            fl >= 0 && !matches!(fl & libc::O_ACCMODE, libc::O_WRONLY | libc::O_RDWR)
+            fl >= 0 && fl & libc::O_ACCMODE == libc::O_RDONLY
         });
         ro.then(|| std::io::Error::from_raw_os_error(libc::EBADF))
     }
```

<!-- gate:plant P3 read_write_stdout_keeps_the_output_and_exits_0 -->
```diff
--- a/crates/mr-cli/src/out.rs
+++ b/crates/mr-cli/src/out.rs
@@ -109,7 +109,7 @@
         let ro = *RO.get_or_init(|| {
             // SAFETY: fcntl(F_GETFL) takes no pointer; a bad fd returns -1.
             let fl = unsafe { libc::fcntl(1, libc::F_GETFL) };
-            fl >= 0 && !matches!(fl & libc::O_ACCMODE, libc::O_WRONLY | libc::O_RDWR)
+            fl >= 0 && !matches!(fl & libc::O_ACCMODE, libc::O_WRONLY)
         });
         ro.then(|| std::io::Error::from_raw_os_error(libc::EBADF))
     }
```

## 8. Spec sentence to row coverage map and the TRACE row

| spec sentence (L27391-27393) | row |
|---|---|
| "A closed pipe (`mr decode ... \| head -1`) ends the output quietly with the verb's own exit code" | `m11_fold_closed_pipe_clean_exit` (existing; unchanged) |
| "any other stdout write error prints \"mr: cannot write the output: <error>\" and turns an exit 0 ... into 1" (`/dev/full`) | `m11_fold_write_error_exits_nonzero` (existing; unchanged) |
| the same, a stdout that cannot be written (item 1) | `read_only_stdout_exits_1_with_the_line`, `no_access_mode_stdout_exits_1_with_the_line` |
| a writable stdout is not flagged | `read_write_stdout_keeps_the_output_and_exits_0` (plant P3) |
| a run that writes nothing to stdout keeps its code | the second half of `read_only_stdout_exits_1_with_the_line` (`vectors --out DIR` keeps 0, `procedure no-such-page` keeps 2) |

The TRACE row is the `design/TRACE_mr_v0_1.md` line of the code block, after the row of
`m11_fold_write_error_exits_nonzero`. The gate's `green` stage runs `trace-quote-check.py`
(the quote is found in the spec: one more row that quotes spec text, nothing new
allowlisted) and `trace-runs-check.py` (no new miss, no unlisted row).

## 9. Toolkit manual delta

None. Toolkit origin/master 67470572, `docs/manual/src/40-cli-reference/45-mr.md` L45, row
"Streams", says: "A reader that closes the pipe early (`mr decode --network testnet ... | head
-1`) only stops the output: the exit code is the verb's own. Any other write error on stdout (a
full disk, `> /dev/full`), from a verb or `--help`, prints `mr: cannot write the output:
<error>` and exits 1. A stdout closed outright (`>&-`) behaves as `> /dev/null`: the output is
discarded and the exit code is the verb's own." It is false of mr today for a read-only stdout
and becomes true with this fix; no toolkit text changes (the ruling's Q3: "Companion: none"). No
`mr` flag or printed text changes, so the manual lockstep rule has nothing to carry.

## 10. Gate

`scripts/mr-output-sink-ro-fix-gate.sh` (header: what it does not cover). Stages: `text` (the
blocks apply), `red` (each RED row as printed fails for the stated reason on the base, the guard
passes, the base case table holds), `green` (the rows pass with the code, the fixed case table
holds, both TRACE checks), `plants` (section 7), `suite` (the whole `mr-cli` suite: only the
section 6 row fails under the code alone; then none), `lints` (`ci/code-docs-check.sh`,
`cargo doc` with `RUSTDOCFLAGS=-D warnings` as CI runs it, `cargo fmt --all --check`,
`cargo clippy -D warnings`), and `self-test` (a broken expected line turns `red` red). The new
script is named in `ci/code-docs-exempt.txt` in the same commit as this document.

## 11. FOLLOWUPS edits (`design/FOLLOWUPS.md`)

The architect's entry (Q3 of the ruling), verbatim, which is filed by the controller in an mr
FOLLOWUPS-only PR and was not on master when this was written:

> ### `mr-output-sink-read-only-stdout` — a stdout opened read-only (`mr --version 1</dev/null`) exits 0 with the output lost
>
> - **Status:** `open`
> - **Owning phase:** `design/FIX_mr_output_sink_read_only.md` (small-fix track), dispatched by the coordinator once the ms, mk and md output-sink folds land, before the next mr release
> - **Source:** coordinator `agent-reports/architect-output-sink-read-only-stdout.md` Q3; the gap was found in ms by `agent-reports/review-fix-ms-output-sink-r1.md` I-2
> - **Tier:** `v0.1-blocker`
> - **Owed:** `crates/mr-cli/src/out.rs` `Sink::stdout` writes through `std::io::stdout()`, whose `write` turns EBADF into a success (std `io/stdio.rs` `handle_ebadf`). So on mr 3815bb4e, `mr --version 1</dev/null` and `mr --help 1</dev/null` exit 0 with nothing on stderr, while `mr --version >/dev/full` exits 1 with `mr: cannot write the output: No space left on device (os error 28)`. The toolkit manual `45-mr.md` L45 ("Any other write error on stdout ... exits 1") is false of it. Owed: the probe ms, mk and md carry (`fcntl(1, F_GETFL)` once, `cfg(unix)`; `libc` is already a dependency, `mr-cli/Cargo.toml:37`), with EBADF kept in `WRITE_ERROR` at the first stdout write, and a row `read_only_stdout_exits_1_with_the_line`. The row: a verb, `--help` and `--version` each exit 1 with `mr: cannot write the output: Bad file descriptor (os error 9)`; a run that writes nothing to stdout keeps its code. It must be RED on 3815bb4e.
> - **Companion:** none. The toolkit sentence becomes true when this ships; no toolkit text changes.

The build's edit, in its design commit: if the entry is on master, its `Status` line becomes
`resolved <the short sha of the build's code commit>`; if it is not, the build adds the entry
above, with that `Status` line, after the last `crash-sweep-*` entry. Nothing else in
FOLLOWUPS changes. (The entry's "ms, mk and md output-sink folds land" condition is met: ms
aa25f960, mk cea6c70b, md ca65cd6d.)

## 12. Version and CHANGELOG

mr's last landed fix (the capacity lever, PR #179, 3815bb4e) changed neither a version nor
`CHANGELOG.md` (`git log -5 --stat` on the base shows its files: code, rows, FIX, gate, TRACE,
FOLLOWUPS, reports); `CHANGELOG.md` was last touched by the 0.1.0-alpha.1 release commit. This fix
follows it: no version bump, no CHANGELOG edit. mr's CHANGELOG has no `[Unreleased]` section; its
one section is written at release from the merged pull requests (`git log --first-parent`), which
this PR's title reaches (P-1, ruled).

## 13. What CI on the PR must show (legs not run locally)

Run locally by the gate: Linux x86_64 glibc, toolchain 1.85.0: the whole `mr-cli` suite, fmt,
clippy, `cargo doc`, the code-docs check, the two TRACE checks.

- macOS (job `cargo test (macos)`, which runs only while the repository variable `MAC_RUNNER`
  is `true` or on a manual `runners: github` run; when it does not run, this leg shows
  nothing): the probe compiles (`libc::fcntl`, `F_GETFL`,
  `O_ACCMODE`, `EBADF` exist there) and the suite is green; `output_errors.rs` is
  `cfg(target_os = "linux")` and compiled out, so the probe's behaviour is not exercised there
  (the same as ms).
- Linux musl: no CI leg (`.github/workflows/ci.yml` L5: "no FreeBSD or musl legs yet"), and
  the gate does not build it; nothing is shown or claimed for musl.
- Windows (job `cargo test (windows)`, advisory): the non-unix branch of `unwritable()` compiles
  under the workflow's `RUSTFLAGS: "-D warnings"` (`libc` is a `cfg(unix)` dependency and is
  named only inside the `cfg(unix)` block) and the suite is green, behaviour unchanged;
  `output_errors.rs` compiled out. The `cargo clippy` and `cargo doc` jobs run on Linux only,
  so no CI job lints or documents that branch.
- The toolkit manual job does not change (section 9).

## 14. Points not decided here (STOPs, proposals)

- No STOP on a word or an exit code: the ruling and the ms rows decide every text and code.
- **P-1 (ruled: no)** No CHANGELOG sentence (section 12).
- **P-2 (ruled: keep)** `fl >= 0 &&` stays; P4 is an equivalent mutant on every target mr is built
  for, and no fourth row is built (section 7).
- **P-3 (ruled: narrower)** The scan keeps its `libc` ban in `out.rs` and anchors the probe's three
  texts (`OUT_ONLY`, section 6); the probe stays in `out.rs`.

## 15. Not in this FIX

- No flag, type or command; no printed text other than the line mr already prints for `/dev/full`.
- No change to `main`'s exit-code arm, to the closed-reader handling, to `>&-`, or to any
  non-unix behaviour.
- No spec or manual text (sections 2 and 9), no version or CHANGELOG edit (section 12).
- The mutation gate and any CI job (the build's, per the repo's gate list).
