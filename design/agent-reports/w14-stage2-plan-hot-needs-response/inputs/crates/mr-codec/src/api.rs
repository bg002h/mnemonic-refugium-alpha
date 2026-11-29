//! The library API for creating a wallet and restoring it from its backup
//! (`design/SPEC_mr_codec_api.md`): `create`, `verify`, `export` and
//! `address`, each `mr`'s verb of that name. Each takes the verb's inputs as a
//! request (by value), a network (required: there is no network-less call) and an `Io`,
//! and returns what `mr` prints with its result. **Stack**: call each on a
//! thread with at least `mr_codec::par::STACK_BYTES` of stack, as `mr` does.
//!
//! A call names its network; this compiles:
//!
//! ```no_run
//! use mr_codec::api::{self, CreateRequest, Network, ScriptedIo};
//! let req = CreateRequest::default();
//! let mut io = ScriptedIo::new("");
//! let _ = api::create(req, Network::Signet, &mut io);
//! ```
//!
//! and the same call without it does not (there is no network-less call):
//!
//! ```compile_fail
//! use mr_codec::api::{self, CreateRequest, Network, ScriptedIo};
//! let req = CreateRequest::default();
//! let mut io = ScriptedIo::new("");
//! let _ = api::create(req, &mut io);
//! ```

pub use crate::app::common::{Failure, Printed, Report, Stream};
pub use crate::app::export::ChildArg;
pub use crate::app::io::{Io, MintedCard, NO_HEIR_FILE, ScriptedIo, WatchDescriptor};
pub use crate::app::request::{
    AddressRequest, ChainRequest, CreateRequest, ExportRequest, GuardRequest, KeyRequest,
    SeatCheckRequest, SeedRequest, SeedView, TipRequest, VerifyRequest,
};
pub use mr_codec::Network;

use zeroize::Zeroizing;

/// What a call returns: the report `mr` prints, and its result.
#[derive(Debug)]
pub struct Outcome<T> {
    /// The lines `mr` prints at the end of the run (`Report::printed`).
    pub report: Report,
    /// `Ok((exit code, value))`, or the failure `mr` prints as `mr: <message>`.
    pub result: Result<(u8, T), Failure>,
}

impl<T> Outcome<T> {
    /// The exit code `mr` exits with.
    pub fn code(&self) -> u8 {
        match &self.result {
            Ok((c, _)) => *c,
            Err(f) => f.code,
        }
    }

    /// Every byte `mr` prints on stdout.
    pub fn stdout(&self) -> String {
        let mut s = String::new();
        for p in self.report.printed() {
            if p.stream == Stream::Stdout {
                s.push_str(&p.text);
                s.push('\n');
            }
        }
        s
    }

    /// Every byte `mr` prints on stderr after the lines its `Io` printed at
    /// once: the report's stderr lines, then `mr: <message>` on a failure.
    /// Holds the seed-print channel's lines (secret): `Zeroizing`.
    pub fn stderr(&self) -> Zeroizing<String> {
        let mut s = Zeroizing::new(String::new());
        for p in self.report.printed() {
            if p.stream == Stream::Stderr {
                s.push_str(&p.text);
                s.push('\n');
            }
        }
        if let Err(f) = &self.result {
            s.push_str("mr: ");
            s.push_str(&f.message);
            s.push('\n');
        }
        s
    }
}

/// Public typed kit, refuge, path and refusal data.
pub mod typed;

/// Public inputs and conditional results for first-card plan analysis.
pub mod plan;

/// Analyze immutable public declarations without keys, effects or admission.
///
/// Call on a worker with at least [`crate::par::STACK_BYTES`] stack bytes.
/// Every known result remains conditional on the supplied declarations.
pub fn analyze_create_plan(req: &plan::PlanRequest, network: Network) -> plan::PlanAnalysis {
    crate::plan_analysis::analyze(req, network)
}

/// The result of creating a card with structured report data.
///
/// Captured data is not a success certificate: always inspect the outcome.
#[derive(Debug)]
pub struct TypedOutcome {
    /// The same result and report returned by the existing create API.
    pub outcome: Outcome<Option<MintedCard>>,
    /// Complete kits captured before the epoch-axis block; empty before that
    /// boundary, including an unacknowledged creator-cannot-spend refusal.
    pub kits: Vec<typed::KitView>,
    /// The selected classified refusal; None on success or any other failure.
    pub failure_kind: Option<typed::FailureKind>,
    /// Checklist item lines, including their two-space, hyphen, space prefix.
    pub closing_checklist: Vec<String>,
    /// Public plate lines belonging to none of the kits, in printed order.
    pub other_plate_lines: Vec<String>,
}

/// Captures result data while forwarding every call to the caller's `Io`.
struct Capture<'a> {
    inner: &'a mut dyn Io,
    minted: Option<MintedCard>,
    descriptors: Vec<WatchDescriptor>,
    address: Option<String>,
    kits: Vec<typed::KitView>,
    failure: Option<typed::FailureKind>,
    closing_checklist: Vec<String>,
    other_plate_lines: Vec<String>,
}

impl Io for Capture<'_> {
    fn ask(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        self.inner.ask(question)
    }
    fn ask_until_empty(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        self.inner.ask_until_empty(question)
    }
    fn ask_secret(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        self.inner.ask_secret(question)
    }
    fn stderr_line(&mut self, line: &str) {
        self.inner.stderr_line(line);
    }
    fn stdout_is_terminal(&self) -> bool {
        self.inner.stdout_is_terminal()
    }
    fn heir_file_check(&mut self, path: &std::path::Path) -> Result<(), Failure> {
        self.inner.heir_file_check(path)
    }
    fn heir_file_write(&mut self, path: &std::path::Path, bytes: &[u8]) -> Result<bool, Failure> {
        self.inner.heir_file_write(path, bytes)
    }
    fn record_minted(&mut self, card: &MintedCard) {
        self.minted = Some(card.clone());
        self.inner.record_minted(card);
    }
    fn record_descriptors(&mut self, descriptors: &[WatchDescriptor]) {
        self.descriptors = descriptors.to_vec();
        self.inner.record_descriptors(descriptors);
    }
    fn record_address(&mut self, address: &str) {
        self.address = Some(address.to_owned());
        self.inner.record_address(address);
    }
    fn record_kits(&mut self, kits: &[typed::KitView]) {
        self.kits = kits.to_vec();
        self.inner.record_kits(kits);
    }
    fn record_failure(&mut self, kind: &typed::FailureKind) {
        self.failure = Some(kind.clone());
        self.inner.record_failure(kind);
    }
    fn record_closing_checklist(&mut self, lines: &[String]) {
        self.closing_checklist = lines.to_vec();
        self.inner.record_closing_checklist(lines);
    }
    fn record_other_plate_lines(&mut self, lines: &[String]) {
        self.other_plate_lines = lines.to_vec();
        self.inner.record_other_plate_lines(lines);
    }
}

impl Capture<'_> {
    /// Finish a run without retracting any callback that preceded a failure.
    fn finish_typed(self, report: Report, result: Result<u8, Failure>) -> TypedOutcome {
        let failure_kind = if result.is_err() { self.failure } else { None };
        TypedOutcome {
            outcome: finish(report, result, self.minted),
            kits: self.kits,
            failure_kind,
            closing_checklist: self.closing_checklist,
            other_plate_lines: self.other_plate_lines,
        }
    }
}

fn capture(io: &mut dyn Io) -> Capture<'_> {
    Capture {
        inner: io,
        minted: None,
        descriptors: Vec::new(),
        address: None,
        kits: Vec::new(),
        failure: None,
        closing_checklist: Vec::new(),
        other_plate_lines: Vec::new(),
    }
}

/// MD-13: a hex value in the lower case `mr`'s parsers give it.
fn lower(v: &mut Option<String>) {
    if let Some(s) = v.as_mut() {
        s.make_ascii_lowercase();
    }
}

/// As `mr`'s `main`: a usage failure drops the usage-quiet trailer lines.
fn finish<T>(mut report: Report, result: Result<u8, Failure>, value: T) -> Outcome<T> {
    if matches!(&result, Err(f) if f.code == crate::app::exit_codes::USAGE) {
        report.drop_usage_quiet();
    }
    Outcome {
        report,
        result: result.map(|c| (c, value)),
    }
}

/// `mr create`: the card a run mints (`None` when it fails before the mint).
pub fn create(
    req: CreateRequest,
    network: Network,
    io: &mut dyn Io,
) -> Outcome<Option<MintedCard>> {
    let mut cap = capture(io);
    let mut report = Report::default();
    let result = crate::app::create::run(&req, network, &mut report, &mut cap);
    let minted = cap.minted.take();
    finish(report, result, minted)
}

/// Create with structured kit, spending and refusal data, preserving the
/// existing create result and both output channels.
///
/// This is not a template-only preview. Requests failing before kit preparation
/// return empty kit data; a later failure retains callbacks already made.
pub fn create_typed(req: CreateRequest, network: Network, io: &mut dyn Io) -> TypedOutcome {
    let mut cap = capture(io);
    let mut report = Report::default();
    let result = crate::app::create::run(&req, network, &mut report, &mut cap);
    cap.finish_typed(report, result)
}

/// `mr verify`: exit code 0 when every check passed, 1 when one failed.
/// `set_id` and `digest` are lower-cased first, as `mr`'s parser does (MD-13).
pub fn verify(mut req: VerifyRequest, network: Network, io: &mut dyn Io) -> Outcome<()> {
    lower(&mut req.set_id);
    lower(&mut req.digest);
    let mut cap = capture(io);
    let mut report = Report::default();
    let result = crate::app::verify::run(&req, network, &mut report, &mut cap);
    finish(report, result, ())
}

/// `mr export`: the descriptors it listed (empty when it listed none).
pub fn export(
    req: ExportRequest,
    network: Network,
    io: &mut dyn Io,
) -> Outcome<Vec<WatchDescriptor>> {
    let mut cap = capture(io);
    let mut report = Report::default();
    let result = crate::app::export::run(&req, network, &mut report, &mut cap);
    let descriptors = std::mem::take(&mut cap.descriptors);
    finish(report, result, descriptors)
}

/// `mr address`: the address it derived (`None` when it refused).
/// `kits_updated` is lower-cased first, as `mr`'s parser does (MD-13).
pub fn address(
    mut req: AddressRequest,
    network: Network,
    io: &mut dyn Io,
) -> Outcome<Option<String>> {
    lower(&mut req.kits_updated);
    let mut cap = capture(io);
    let mut report = Report::default();
    let result = crate::app::address::run(&req, network, &mut report, &mut cap);
    let address = cap.address.take();
    finish(report, result, address)
}

#[cfg(test)]
mod capture_tests {
    use super::*;

    #[test]
    fn typed_capture_retains_callbacks_after_later_failure() {
        let kit = typed::KitView {
            name: "alice".into(),
            role: typed::RoleKind::Creator,
            ms1_plates: vec!['A'],
            mk1_plates: vec![0],
            root_plates: vec![],
            card_mode: None,
            lines: vec!["  ms1 plate of A".into()],
            plate_lines: vec!["kit alice, ms1 plate of A: engrave letter A".into()],
            notes: vec!["    a public note".into()],
            refuges: vec![],
        };
        let mut inner = ScriptedIo::new("");
        let mut cap = capture(&mut inner);
        cap.record_kits(std::slice::from_ref(&kit));
        cap.record_other_plate_lines(&["an extra plate".into()]);
        cap.record_closing_checklist(&["  - keep the card".into()]);
        let mut report = Report::default();
        report.line("earlier output");
        let out = cap.finish_typed(report, Err(Failure::fail("later failure")));
        assert_eq!(out.kits, vec![kit]);
        assert_eq!(out.other_plate_lines, ["an extra plate"]);
        assert_eq!(out.closing_checklist, ["  - keep the card"]);
        assert_eq!(out.failure_kind, None);
        assert_eq!(out.outcome.stdout(), "earlier output\n");
        assert_eq!(out.outcome.result.unwrap_err().message, "later failure");
    }
}
