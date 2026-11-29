//! `mr`'s `Io` (design/SPEC_mr_codec_api.md section 4.2): the terminal
//! prompts of `common.rs` and the writer of `out.rs`, unchanged.

use zeroize::Zeroizing;

use crate::common::Failure;
use crate::io::Io;

/// `mr`'s `Io`: the terminal prompts of `common.rs` and the writer of
/// `out.rs`, unchanged.
#[derive(Default)]
pub struct TerminalIo {
    /// The `--heir-file` plan `heir_file_check` made, which
    /// `heir_file_write` takes.
    heir: Option<crate::export::HeirPlan>,
}

impl Io for TerminalIo {
    fn ask(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        crate::common::ask(question)
    }

    fn ask_until_empty(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        crate::common::ask_until_empty(question)
    }

    fn ask_secret(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        crate::common::ask_secret(question)
    }

    fn stderr_line(&mut self, line: &str) {
        crate::out::Sink::stderr().line(format_args!("{line}"));
    }

    fn stdout_is_terminal(&self) -> bool {
        crate::out::stdout_is_terminal()
    }

    fn heir_file_check(&mut self, path: &std::path::Path) -> Result<(), Failure> {
        self.heir = Some(crate::export::heir_check(path)?);
        Ok(())
    }

    fn heir_file_write(&mut self, path: &std::path::Path, bytes: &[u8]) -> Result<bool, Failure> {
        let plan = self.heir.take().expect("checked with the path");
        crate::export::write_heir(path, plan, bytes).map_err(|e| match e {
            crate::export::HeirWriteError::Refused(m) => Failure::fail(m),
            crate::export::HeirWriteError::Io(e) => {
                Failure::fail(format!("cannot write the heir file (`--heir-file`): {e}"))
            }
        })
    }
}
