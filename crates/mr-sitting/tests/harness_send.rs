//! Harness self-test: `Live::send` to a child that has already exited.

use crate::common::{Live, Opts};
use std::path::Path;

fn bare() -> Opts<'static> {
    Opts {
        env: Vec::new(),
        runtime: None,
        wrapped: false,
        memlock_8m: false,
    }
}

/// A child that exits at once (`true`) closes its stdin; the test's later
/// `send` hits a broken pipe. That is not a panic: the test's assertions on
/// the exit status and output judge the run.
#[test]
fn harness_send_to_exited_child_is_not_a_panic() {
    let mut live = Live::start(Path::new("/bin/true"), &[], &bare());
    live.wait_exited();
    live.send("first line");
    live.send("second line");
    let run = live.finish();
    assert_eq!(run.code, 0);
}
