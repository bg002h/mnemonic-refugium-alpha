//! `mr-sitting` (spec `design/SPEC_mr_sitting.md`): the program that makes
//! the seeds of an I1 plan on the offline computer, checks plates, and runs
//! `mr root` and `mr child`'s bodies. Linux only (M13).
// Items the later steps use (`sit`, `verify`) are dead until they land.
#![allow(dead_code)]

/// Any other target: one line and exit 2, reading no argument and no file
/// (ST-START-10).
#[cfg(not(target_os = "linux"))]
fn main() -> std::process::ExitCode {
    eprintln!("mr-sitting: this program runs on Linux only (it is made for the mr-sitting-stick)");
    std::process::ExitCode::from(2)
}

#[cfg(target_os = "linux")]
mod brought;
#[cfg(target_os = "linux")]
mod closing;
#[cfg(target_os = "linux")]
mod draws;
#[cfg(target_os = "linux")]
mod emulator;
#[cfg(target_os = "linux")]
mod glossary;
#[cfg(target_os = "linux")]
mod hardening;
#[cfg(target_os = "linux")]
mod hot;
#[cfg(target_os = "linux")]
mod kit;
#[cfg(target_os = "linux")]
mod logger;
#[cfg(target_os = "linux")]
mod net;
#[cfg(target_os = "linux")]
mod picotool;
#[cfg(target_os = "linux")]
mod practice;
#[cfg(target_os = "linux")]
mod practice_gen;
#[cfg(target_os = "linux")]
mod practice_ui;
#[cfg(target_os = "linux")]
mod rootchild;
#[cfg(target_os = "linux")]
mod session;
#[cfg(target_os = "linux")]
mod sit;
#[cfg(target_os = "linux")]
mod start;
#[cfg(target_os = "linux")]
mod steps;
#[cfg(target_os = "linux")]
mod tui;
#[cfg(target_os = "linux")]
mod valve;
#[cfg(target_os = "linux")]
mod verify;
#[cfg(target_os = "linux")]
mod version;
#[cfg(all(test, target_os = "linux"))]
mod w1t_tests;
#[cfg(target_os = "linux")]
mod wipe;

#[cfg(target_os = "linux")]
mod cli {
    use clap::builder::TypedValueParser as _;
    use clap::{Args, Parser, Subcommand};
    use mr_codec::Network;
    use std::path::PathBuf;

    /// B to P, or `none`.
    const MASK_LETTERS: [&str; 16] = [
        "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "none",
    ];

    /// The seed letters, A to P.
    const LETTERS: [&str; 16] = [
        "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P",
    ];

    fn parse_network(s: &str) -> Result<Network, String> {
        s.parse::<Network>()
            .map_err(|_| "use main, signet, testnet or regtest".to_owned())
    }

    /// `mr-sitting`: the plan-driven sitting, `verify`, `root`, `child`, `practice`, `glossary`, `kit-write`, `kit-wipe`, `erase-sealed`.
    #[derive(Parser)]
    #[command(name = "mr-sitting", bin_name = "mr-sitting")]
    pub struct Cli {
        #[command(subcommand)]
        pub command: Command,
    }

    /// The subcommands (§3.1, spec S3 K9).
    #[derive(Subcommand)]
    pub enum Command {
        /// The plan-driven session.
        Sit(SitArgs),
        /// Check a plate against the plan and its hand-back.
        Verify(VerifyArgs),
        /// Make a root (`mr root`'s job).
        Root(RootCmd),
        /// Print or check a root's children (`mr child`'s job).
        Child(ChildCmd),
        /// Run a practice sitting on signet from a built-in case (with no case, list them).
        Practice(PracticeArgs),
        /// What each term the sitting uses means (every entry, or the one named).
        Glossary(GlossaryArgs),
        /// Write a kit payload plan from mr-gui to the SeedHammer (in BOOTSEL).
        KitWrite(KitWriteArgs),
        /// Overwrite the SeedHammer's kit payload with random bytes (in BOOTSEL).
        KitWipe,
        /// Erase a sitting's sealed payload from the SeedHammer (in BOOTSEL).
        EraseSealed,
    }

    /// `kit-write`'s argument (K9.1).
    #[derive(Args)]
    pub struct KitWriteArgs {
        /// The kit payload plan file mr-gui saved.
        #[arg(long, value_name = "FILE")]
        pub kit: PathBuf,
    }

    /// `practice`'s arguments (§T12.1).
    #[derive(Args)]
    pub struct PracticeArgs {
        /// The case to run, as mr-sitting practice lists it.
        #[arg(value_name = "CASE")]
        pub case: Option<String>,
        /// The folder for the practice files: it must exist and hold none of them (default: a new folder practice-<case> here).
        #[allow(rustdoc::invalid_html_tags)]
        #[arg(long, value_name = "DIR", requires = "case")]
        pub dir: Option<PathBuf>,
    }

    /// `glossary`'s argument (§T13.1).
    #[derive(Args)]
    pub struct GlossaryArgs {
        /// The term, in any case; a space reads as -.
        #[arg(value_name = "TERM")]
        pub term: Vec<String>,
    }

    /// `sit`'s arguments.
    #[derive(Args)]
    pub struct SitArgs {
        /// The plan file (I1).
        #[arg(long)]
        pub plan: PathBuf,
        /// The hand-back to write (I2); it must not exist.
        #[arg(long)]
        pub hand_back: PathBuf,
        /// The closing check input (I8); needs `--closing-out`.
        #[arg(long, requires = "closing_out")]
        pub closing_in: Option<PathBuf>,
        /// The closing check result to write (I9); needs `--closing-in`.
        #[arg(long, requires = "closing_in")]
        pub closing_out: Option<PathBuf>,
    }

    /// `verify`'s arguments.
    #[derive(Args)]
    pub struct VerifyArgs {
        /// The plan file (I1).
        #[arg(long)]
        pub plan: PathBuf,
        /// The hand-back (I2).
        #[arg(long)]
        pub hand_back: PathBuf,
        /// Check seed `<L>`.
        #[arg(long, group = "selector", value_name = "L",
              value_parser = clap::builder::PossibleValuesParser::new(LETTERS).map(|s| s.to_ascii_uppercase()),
              ignore_case = true)]
        pub key: Option<String>,
        /// Check root `<n>`.
        #[arg(long, group = "selector", value_name = "n")]
        pub root: Option<u32>,
        /// Check the phone wallet seed.
        #[arg(long, group = "selector")]
        pub hot: bool,
    }

    /// `root`'s arguments.
    #[derive(Args)]
    pub struct RootCmd {
        /// Network: main, signet, testnet or regtest.
        #[arg(long, required = true, value_parser = parse_network)]
        pub network: Network,
        /// The letters this root's plate names, B to P, or `none`.
        #[arg(long, required = true, value_delimiter = ',', num_args = 1, value_name = "L,…",
              value_parser = clap::builder::PossibleValuesParser::new(MASK_LETTERS).map(|s| if s.eq_ignore_ascii_case("none") { "none".to_string() } else { s.to_ascii_uppercase() }),
              ignore_case = true)]
        pub letters: Vec<String>,
        /// Where the draws come from; they are read from stdin.
        #[arg(long, required = true, value_enum)]
        pub from: crate::rootchild::From,
    }

    /// `child`'s arguments: `mr child`'s, and the network.
    #[derive(Args)]
    pub struct ChildCmd {
        /// Network: main, signet, testnet or regtest.
        #[arg(long, required = true, value_parser = parse_network)]
        pub network: Network,
        #[command(flatten)]
        pub args: mr_cli::child::ChildArgs,
    }
}

/// The worker's stack (spec §2.1): mr-sitting's own 1 MiB, not
/// `par::STACK_BYTES`; measured use is 104 kB (W1b). A sweep's 64 MiB spawn
/// fails under the lock and its chunk runs on this thread (`par.rs`).
#[cfg(target_os = "linux")]
const WORKER_STACK: usize = 1 << 20;

#[cfg(target_os = "linux")]
#[global_allocator]
static VALVE: valve::Valve = valve::Valve;

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    // W1b: one malloc arena, so no thread reserves its own 64 MiB arena (the
    // reservation counts against RLIMIT_MEMLOCK under the lock).
    // SAFETY: mallopt takes two integers; no other thread exists yet.
    unsafe {
        libc::mallopt(libc::M_ARENA_MAX, 1);
    }
    mr_cli::install_panic_hook();
    // Hardening runs on the worker, after the spawn (§2.1), at §3.3 step 4
    // (`start::host_checks`, E-SIT-48).
    let worker = std::thread::Builder::new()
        .name("mr-sitting".into())
        .stack_size(WORKER_STACK)
        .spawn(run_main)
        .expect("spawn the mr-sitting thread");
    // A panic in the worker is a bug: exit 101, as a panicking main does.
    let code = worker.join().unwrap_or(101);
    // Waits for live closing-check runs; ends the watcher's grace.
    wipe::finished();
    std::process::ExitCode::from(code)
}

/// `mr-sitting --version`'s text: `<CARGO_PKG_VERSION> (<mr_cli::GIT_COMMIT>)`.
#[cfg(target_os = "linux")]
fn version() -> &'static str {
    static V: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    V.get_or_init(|| format!("{} ({})", env!("CARGO_PKG_VERSION"), mr_cli::GIT_COMMIT))
}

/// A subcommand's body, run after the start checks.
#[cfg(target_os = "linux")]
type Body = Box<dyn FnOnce(&mut mr_cli::common::Report) -> Result<u8, mr_cli::common::Failure>>;

#[cfg(target_os = "linux")]
fn run_main() -> u8 {
    use clap::{CommandFactory, FromArgMatches};
    use mr_cli::common::Report;
    use std::io::Write;
    use zeroize::Zeroizing;

    let args: Zeroizing<Vec<String>> = Zeroizing::new(
        std::env::args_os()
            .map(|a| a.to_string_lossy().into_owned())
            .collect(),
    );
    let parsed = cli::Cli::command()
        .version(version())
        .try_get_matches_from(args.iter())
        .and_then(|m| cli::Cli::from_arg_matches(&m));
    let cli = match parsed {
        Ok(c) => c,
        Err(e) => {
            // `--help` and `--version` go to stdout, exit 0; a usage error
            // to stderr, exit 2.
            let text = e.render().to_string();
            if e.use_stderr() {
                let _ = write!(std::io::stderr(), "{text}");
            } else {
                let _ = write!(std::io::stdout(), "{text}");
            }
            return u8::try_from(e.exit_code()).unwrap_or(2);
        }
    };
    let (network, run): (mr_codec::Network, Body) = match cli.command {
        cli::Command::Root(a) => (
            a.network,
            Box::new(move |r: &mut Report| rootchild::root(&a.letters, a.from, a.network, r)),
        ),
        cli::Command::Child(a) => (
            a.network,
            Box::new(move |r: &mut Report| mr_cli::child::run(&a.args, a.network, r)),
        ),
        cli::Command::Sit(a) => return sit::sit(&a),
        cli::Command::Verify(a) => return sit::verify(&a),
        cli::Command::Practice(a) => return sit::practice(&a),
        cli::Command::Glossary(a) => return glossary_verb(&a.term),
        cli::Command::KitWrite(a) => return kit::kit_write(&a.kit),
        cli::Command::KitWipe => return kit::kit_wipe(),
        cli::Command::EraseSealed => return kit::erase_sealed(),
    };
    // §3.3 steps 5 and 6: the network test, then the logging terminal.
    let mut ui = net::LineUi;
    if start::host_checks(&network.to_string(), &mut ui).is_err() {
        let _ = writeln!(std::io::stderr(), "{}", net::NET_STOPPED);
        return 1;
    }
    let mut report = Report::default();
    let result = run(&mut report);
    mr_cli::finish(result, report)
}

/// `mr-sitting glossary [<term>]` (§T13.1): no hardening, lock or file.
#[cfg(target_os = "linux")]
fn glossary_verb(term: &[String]) -> u8 {
    use std::io::Write;
    let mut out = String::new();
    if term.is_empty() {
        out.push_str(glossary::ST_G_01);
        out.push('\n');
        for e in glossary::ENTRIES {
            out.push_str(e);
            out.push('\n');
        }
    } else if let Some(e) = glossary::lookup(term) {
        out.push_str(e);
        out.push('\n');
    } else {
        let _ = writeln!(std::io::stderr(), "{}", glossary::st_g_02(&term.join(" ")));
        return 2;
    }
    let _ = write!(std::io::stdout(), "{out}");
    0
}
