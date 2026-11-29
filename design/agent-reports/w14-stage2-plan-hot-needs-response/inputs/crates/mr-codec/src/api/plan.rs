//! Public declarations and conditional facts for a prospective first card.
//!
//! A plan does not verify keys, admit a card or authorize creation. Identity,
//! missing-input distinctions and fact meanings follow API specification 3.8
//! and `design/SPEC_w14_stage2_plan_analysis.md`.
use super::typed::{Opens, Who};

/// Opaque caller identity; equality has meaning only within its namespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PlanId(pub u64);

/// Unentered is different from an explicitly empty, independent or default choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanInput<T> {
    Unentered,
    Declared(T),
}

/// Every value is conditional on the public plan; no variant admits a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanFact<T> {
    KnownUnderPlan(T),
    Incomplete(Vec<PlanIssue>),
    Invalid(Vec<PlanIssue>),
    Unavailable(Vec<PlanIssue>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanContext {
    FirstCard,
    Addendum,
    Successor,
    Upgrade,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanText {
    pub id: PlanId,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanTip {
    pub id: PlanId,
    pub height: u32,
    pub median_time: u32,
}

/// No keys, seed words, paths to files, admitted cards, trees or Io.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRequest {
    pub id: PlanId,
    pub context: PlanInput<PlanContext>,
    pub tip: PlanInput<PlanTip>,
    pub policy: PlanInput<PlanPolicy>,
    pub refuges: Vec<PlanRefuge>,
    pub seats: PlanInput<Vec<PlanSeat>>,
    pub groups: PlanInput<Vec<PlanGroup>>,
    pub people: PlanInput<Vec<PlanPerson>>,
    pub roles: PlanInput<Vec<PlanRole>>,
}

/// None selects create's default for room/horizon; lead is always explicit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanPolicy {
    pub room: Option<u16>,
    pub horizon: Option<u32>,
    pub min_lead_days: u32,
    pub accept_tip: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanCatalogue {
    OwnerHeir,
    OwnerHeirTr,
    TwoOfThreeHeir,
    TwoOfThreeHeirTr,
    ThreeOfFiveTwoHeirs,
    ThreeOfFiveTwoHeirsTr,
    Gift,
    GiftTr,
    GiftSolo,
    GiftSoloTr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanTemplate {
    Catalogue(PlanCatalogue),
    Custom(PlanText),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanSlots {
    None,
    Classic,
    Rows(PlanText),
}

/// Absent blocks uses the catalogue default only for a catalogue template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanAxis {
    pub delta_blocks: Option<u32>,
    pub delta_seconds: Option<u32>,
    pub anchor_height: Option<u32>,
    pub anchor_time: Option<u32>,
    pub epochs: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRefuge {
    pub id: PlanId,
    pub name: PlanInput<Option<String>>,
    pub template: PlanInput<PlanTemplate>,
    pub slots: PlanInput<PlanSlots>,
    pub axis: PlanInput<PlanAxis>,
    pub own_wallet: PlanInput<Vec<usize>>,
    pub fixed: PlanInput<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanSeat {
    pub id: PlanId,
    pub typed: u8,
    pub group: PlanInput<PlanId>,
}

/// Earlier is a declaration of source origin, not an admitted chain context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanOrigin {
    Current,
    Earlier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanIndex {
    Undetermined,
    Declared(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanDependency {
    SeatGrown,
    Grandchild,
    OwnRoot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanSeedOrigin {
    Independent,
    Root {
        origin: PlanOrigin,
    },
    RootChild {
        root: PlanId,
        origin: PlanOrigin,
        index: PlanIndex,
    },
    HotChild {
        parent: PlanId,
        origin: PlanOrigin,
        words: u8,
        index: PlanIndex,
    },
    Unsupported(PlanDependency),
}

/// None is a root's lack of seat letter or a hot child's pending letter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanGroup {
    pub id: PlanId,
    pub letter: PlanInput<Option<char>>,
    pub origin: PlanInput<PlanSeedOrigin>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanPerson {
    pub id: PlanId,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanRoleKind {
    Creator,
    Heir,
    Cosigner,
    Executor,
    Gift,
    Helper,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRole {
    pub person: PlanId,
    pub kind: PlanRoleKind,
    pub held_groups: PlanInput<Vec<PlanId>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanValueSource {
    Explicit,
    CreateDefault,
    CatalogueDefault,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanValue<T> {
    pub value: T,
    pub source: PlanValueSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanMapping {
    pub id: PlanId,
    pub typed: u8,
    pub stored: u8,
}

/// No layout supplied by a caller can override these derived values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanLayout {
    pub base: u32,
    pub room: PlanValue<u16>,
    pub total_slots: u16,
    pub horizon: PlanValue<u32>,
    pub min_lead_days: u32,
    pub lead_blocks: i64,
    pub lead_seconds: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanNormalizedRefuge {
    pub id: PlanId,
    pub shape: usize,
    pub name: Option<String>,
    /// Placeholder template in shape-local numbering; never a keyed descriptor.
    pub template: String,
    pub local_to_stored: Vec<u8>,
    pub slot_base: u16,
    pub slot_count: u8,
    /// Canonical rows 1 onward; slot 0 is implicit and is not an own-wallet row.
    pub rows: Vec<String>,
    pub delta_blocks: PlanValue<Option<u32>>,
    pub delta_seconds: Option<u32>,
    pub anchor_height: Option<u32>,
    pub anchor_time: Option<u32>,
    pub epochs: bool,
    pub own_wallet: Vec<usize>,
    pub fixed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanEpoch {
    Selected(u64),
    NoQualifyingEpoch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanTiming {
    pub tip: PlanTip,
    pub epoch: PlanEpoch,
    /// The existing codec's duration text; absent when the axis is absent.
    pub delta_blocks_duration: Option<String>,
    pub delta_seconds_duration: Option<String>,
}

/// Raw conditions retain reached absolute locks as well as per-deposit waits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanCondition {
    Height { block: u32, reached: bool },
    Time { seconds: u32, reached: bool },
    WaitBlocks(u32),
    WaitSeconds(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanPath {
    pub number: usize,
    pub seats: Vec<PlanId>,
    pub quorum: usize,
    /// RequiredWith carries stored seat numbers, as in actual typed reporting.
    pub who: Who,
    pub conditions: Vec<PlanCondition>,
    pub opens: Vec<Opens>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanHolder {
    pub person: PlanId,
    pub role: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanSeatView {
    pub seat: PlanId,
    pub stored: u8,
    pub group: PlanId,
    pub holders: Vec<PlanHolder>,
    pub paths: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanAloneCell {
    Alone,
    With(Vec<PlanId>),
    Never,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanAloneRow {
    pub person: PlanId,
    pub signs_nothing: bool,
    pub cells: Vec<PlanFact<PlanAloneCell>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRootLetters {
    pub root: PlanId,
    pub letters: Vec<char>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanNeeds {
    pub path: usize,
    pub quorum: usize,
    pub person: PlanId,
    /// Retained non-root-attributed seat groups in stored-seat order, once each.
    /// A hot witness names its child, even when its parent grants access.
    /// These are not necessarily directly held phrases or independent entropy.
    pub held_groups: Vec<PlanId>,
    pub from_roots: Vec<PlanRootLetters>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanCreator {
    Holds,
    Regrow {
        path: usize,
        roots: Vec<PlanRootLetters>,
    },
    NoHeldSeatOrRegrowPath,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRefugeAnalysis {
    pub id: PlanId,
    pub normalized: PlanFact<PlanNormalizedRefuge>,
    pub timing: PlanFact<PlanTiming>,
    pub paths: PlanFact<Vec<PlanPath>>,
    pub seats: PlanFact<Vec<PlanSeatView>>,
    pub alone: PlanFact<Vec<PlanAloneRow>>,
    pub needs: PlanFact<Vec<PlanNeeds>>,
    pub creator: PlanFact<PlanCreator>,
    pub revocable_gift: PlanFact<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanCounts {
    pub refuges: PlanFact<usize>,
    pub paths: PlanFact<usize>,
    pub people: PlanFact<usize>,
    pub groups: PlanFact<usize>,
}

/// Diagnostics are for display; callers branch on code and fact variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanIssue {
    pub code: PlanIssueCode,
    pub refuge: Option<PlanId>,
    pub field: String,
    pub input_index: Option<usize>,
    pub source: Option<PlanId>,
    pub line: Option<usize>,
    pub detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanIssueCode {
    Missing,
    UnsupportedContext,
    DuplicateId,
    DuplicateName,
    InvalidTemplate,
    InvalidMapping,
    InvalidRows,
    InvalidAxis,
    InvalidPolicy,
    InvalidTip,
    InvalidPeople,
    InvalidGroups,
    InvalidRoot,
    InvalidHot,
    UnsupportedDependency,
    NoQualifyingEpoch,
    CollapsedPathLimit,
    CountingUnavailable,
    CollaboratorLimit,
    InternalInvariant,
}

/// Upper bound per person/path collaborator search, not a false-negative result.
pub const PLAN_COLLABORATOR_STEPS: u32 = 65_536;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanAnalysis {
    /// Exact public input snapshot, including unentered/default distinctions.
    pub basis: PlanRequest,
    pub network: super::Network,
    pub context: PlanFact<PlanContext>,
    pub tip: PlanFact<PlanTip>,
    pub layout: PlanFact<PlanLayout>,
    pub mappings: PlanFact<Vec<PlanMapping>>,
    pub counts: PlanCounts,
    pub refuges: Vec<PlanRefugeAnalysis>,
    /// Non-blocking tip notes, with current codec wording and order.
    pub notes: Vec<String>,
}
