//! Exit codes (plan D9).
//!
//! `repair` exits as the spec pins (§3 string layer: "exits 0 when nothing was
//! corrected, 5 when something was and 2 when it fails, as `md repair`
//! does"). Every other verb follows md-cli: 0 success, 2 a usage error (clap
//! errors and bad-argument values), 1 any other refusal or error (*default*,
//! pinned here for the Go port).
//! `mr`'s part of this module; the rest is `mr_codec::app::exit_codes`.

#[allow(unused_imports)]
pub use mr_codec::app::exit_codes::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_codes_pinned() {
        assert_eq!(
            (SUCCESS, FAILURE, USAGE),
            (0, 1, 2),
            "md-cli's codes (plan D9)"
        );
        assert_eq!(
            (REPAIR_CLEAN, REPAIR_CORRECTED, REPAIR_FAILED),
            (0, 5, 2),
            "spec §3"
        );
        // The library's repair outcome codes are the same numbers.
        assert_eq!(
            (REPAIR_CLEAN, REPAIR_CORRECTED, REPAIR_FAILED),
            (
                mr_codec::repair::EXIT_CLEAN,
                mr_codec::repair::EXIT_CORRECTED,
                mr_codec::repair::EXIT_FAILED
            )
        );
        // clap exits with 2 on a usage error, matching USAGE.
        assert_eq!(
            clap::Error::new(clap::error::ErrorKind::InvalidValue).exit_code(),
            2
        );
    }
}
