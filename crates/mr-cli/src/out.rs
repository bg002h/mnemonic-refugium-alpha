//! The one writer (review M13a r4 r4-i-1; r5): every byte `mr` writes to
//! stdout or stderr goes through [`Sink`]. No other file of the CLI names
//! a standard stream or a printing macro (the row
//! `m13a_fold_r5_single_writer_source_scan` checks it).
//!
//! The writer prints what it is given. What keeps a secret off the
//! output is how each message is built (the allowlist, errata E47; review
//! M13a r5): a text the user supplied is quoted only when it parsed as a
//! public typed value (a card string, an xpub, a fingerprint, a path, a
//! number, a verb, a flag name, a row operation, a language name, one of
//! clap's possible values, a checked role or device name, or a template
//! printed from its parsed form); anything else is named by its flag and
//! position. The report's own lines are never examined. The exceptions,
//! and the only ones, that print text derived from a secret input:
//! - the seed-print channel ([`Sink::secret_line`], written by
//!   `Report::write` alone: spec §5c's "seed n read as" lines, a seed's
//!   word 1 and the hot child's words, all on stderr);
//! - the `--word1` refusal's nearest list words (spec §5c, E29), marked by
//!   `Failure::keep`, set in one place;
//! - a role or device name that passed `common::label_secret` where it is
//!   taken.

/// The first stdout write error other than a closed pipe (review M11 r2
/// N-I-2): `main` then exits 1 with "mr: cannot write the output: …".
pub static WRITE_ERROR: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// A standard stream that stops writing once a write fails, instead of
/// panicking as `println!` does (review M11 n-5). A closed pipe (`mr … |
/// head -1`, `ErrorKind::BrokenPipe`) only stops the output; any other
/// stdout error (a full disk) is kept in [`WRITE_ERROR`], so the run fails
/// (r2 N-I-2).
pub struct Sink {
    out: Box<dyn std::io::Write>,
    closed: bool,
    stdout: bool,
}

impl Sink {
    /// Stdout.
    pub fn stdout() -> Sink {
        Sink {
            out: Box::new(std::io::stdout()),
            closed: false,
            stdout: true,
        }
    }

    /// Stderr.
    pub fn stderr() -> Sink {
        Sink {
            out: Box::new(std::io::stderr()),
            closed: false,
            stdout: false,
        }
    }

    fn raw(&mut self, t: &str) {
        if self.closed {
            return;
        }
        let r = match unwritable().filter(|_| self.stdout) {
            Some(e) => Err(e),
            None => self.out.write_all(t.as_bytes()).and_then(|()| {
                if self.stdout {
                    self.out.flush()
                } else {
                    Ok(())
                }
            }),
        };
        if let Err(e) = r {
            self.closed = true;
            if self.stdout && e.kind() != std::io::ErrorKind::BrokenPipe {
                let _ = WRITE_ERROR.set(e.to_string());
            }
        }
    }

    /// Writes text.
    pub fn text(&mut self, t: std::fmt::Arguments<'_>) {
        self.raw(&t.to_string());
    }

    /// Writes a line.
    pub fn line(&mut self, t: std::fmt::Arguments<'_>) {
        self.text(format_args!("{t}\n"));
    }

    /// Writes a line of the seed-print channel: **the one channel** that
    /// prints a seed's words (spec §5c: "seed n read as" lines, a seed's
    /// word 1, the hot child's words; stderr only).
    pub fn secret_line(&mut self, t: &str) {
        debug_assert!(!self.stdout, "the seed-print channel is stderr");
        self.raw(&format!("{t}\n"));
    }
}

/// std's stdout reports EBADF as a successful write, so a stdout that cannot
/// write (opened read-only, `1</dev/null`, or with Linux's access mode 3)
/// would lose the output and exit 0. Checked once, at the first stdout write
/// (clap's `--help` and `--version` go through [`Sink::stdout`] too): then
/// EBADF is the write error, kept in [`WRITE_ERROR`] like any other. A run
/// that writes nothing to stdout is not touched, and a closed stdout (`>&-`)
/// is not flagged. Not unix: `None`.
fn unwritable() -> Option<std::io::Error> {
    #[cfg(unix)]
    {
        static RO: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let ro = *RO.get_or_init(|| {
            // SAFETY: fcntl(F_GETFL) takes no pointer; a bad fd returns -1.
            let fl = unsafe { libc::fcntl(1, libc::F_GETFL) };
            fl >= 0 && !matches!(fl & libc::O_ACCMODE, libc::O_WRONLY | libc::O_RDWR)
        });
        ro.then(|| std::io::Error::from_raw_os_error(libc::EBADF))
    }
    // Windows: std turns only an invalid handle into a success, so a
    // read-only handle's error reaches the sink as written.
    #[cfg(not(unix))]
    {
        None
    }
}

/// Whether stdout is a terminal (errata E52, review r1 N-2: a missing-seat
/// line printed on stdout is not repeated on stderr then).
pub fn stdout_is_terminal() -> bool {
    use std::io::IsTerminal;
    std::io::stdout().is_terminal()
}

/// Writes clap's `--help` or `--version` text on stdout (styled on a
/// terminal): static text, printed as it is (review M13a r5 r5-n-2).
pub fn help(e: &clap::Error) {
    use std::io::IsTerminal;
    let r = e.render();
    let t = if std::io::stdout().is_terminal() {
        r.ansi().to_string()
    } else {
        r.to_string()
    };
    Sink::stdout().text(format_args!("{t}"));
}

/// Writes a question on stderr, with no line end, and flushes it.
pub fn prompt(question: &str) {
    let mut e = Sink::stderr();
    e.text(format_args!("{question} "));
    let _ = e.out.flush();
}

/// The line a panic prints (review M13a r5 r5-n-1): a fixed text and the
/// source location, never the panic's payload, which may quote a value.
pub fn panic_line(file: &str, line: u32) -> String {
    format!("mr: internal error (a bug) at {file}:{line}; please report it")
}

/// What a panic prints (`main`'s panic hook): [`panic_line`] through the
/// writer, and nothing of the payload.
pub fn panic(info: &std::panic::PanicHookInfo<'_>) {
    let (file, line) = info.location().map_or(("?", 0), |l| (l.file(), l.line()));
    Sink::stderr().line(format_args!("{}", panic_line(file, line)));
}
