//! Evidence of charged and retained work (´[DESIGN-def:operation:observations]´).

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::{Allowance, CoverageUnit, Dimension, InitialSpent, Natural, QuestionScope, RefusalIdentity};

/// The identity of the selected immutable schedule
/// (´[DESIGN-dec:execution:question-edition]´),
/// (´[DESIGN-sig:execution:account-snapshot-readings]´).
///
/// Only the library supplies the schedule identity
/// (´[DESIGN-dec:execution:provider-fixed-snapshots]´).
///
/// ```
/// use pn_operation_account::*;
/// fn make() -> Amounts { Amounts { work: Natural::from(1_u64), invocations: Natural::from(0_u64) } }
/// ```
///
/// ```compile_fail,E0451
/// use pn_operation_account::*;
/// fn make() -> ScheduleIdentity { ScheduleIdentity { registration: None, suppliers: Default::default() } }
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct ScheduleIdentity {
    registration: Option<(u32, u32)>,
    suppliers: BTreeSet<&'static str>,
}

impl ScheduleIdentity {
    /// Schedule code and edition code where assigned
    /// (´[DESIGN-def:execution:question-exhaustion-projection]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    // Justified: The public design omits a promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn registration(&self) -> Option<(u32, u32)> {
        self.registration
    }

    /// Cost identities selected beside the schedule
    /// (´[DESIGN-dec:execution:question-edition]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    // Justified: The public design omits a promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn suppliers(&self) -> &BTreeSet<&'static str> {
        &self.suppliers
    }
}

/// Exact amounts in both dimensions
/// (´[DESIGN-dec:execution:question-dimensions]´).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Amounts {
    /// Scheduled work.
    pub work: Natural,
    /// Consumer invocations.
    pub invocations: Natural,
}

/// Charges of the observed operation apart from its initial vector
/// (´[DESIGN-def:operation:observations]´).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Completion {
    /// A completed total certified at the barrier.
    Certified(Amounts),
    /// Charges reached without a certified total.
    Reached(Amounts),
}

/// A scheduled question included in an admission
/// (´[DESIGN-tab:execution:question-catalogue]´).
///
/// A reader cannot require `Clone` here
/// (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<CoverageStatus>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<Question>();
/// ```
/// A reader cannot require `Copy` here
/// (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Copy>() {}
/// require::<CoverageStatus>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Copy>() {}
/// require::<Question>();
/// ```
///
/// A match leaves room for further alternatives
/// (´[DESIGN-verif:compatibility:public-alternative-controls]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &Question) {
///     match value {
///         Question::Framing => (),
///         Question::ContractPreparation => (),
///         Question::SchemaJudgment => (),
///         Question::DocumentConstruction => (),
///         Question::TypedReading => (),
///         Question::PredicateJudgment => (),
///         Question::ResidentEncoding => (),
///         Question::NameJudgment => (),
///         Question::ReferenceBinding => (),
///         Question::RequestAdmission => (),
///         Question::ExecutablePreparation => (),
///         Question::FieldCompletion => (),
///         Question::SuppliedInvocation => (),
///         Question::BatchIntake => (),
///         Question::IndexLookup => (),
///         Question::CohortResolution => (),
///         Question::EnumerationEnd => (),
///         Question::HistoricalAssociation => (),
///         Question::AnswerConsistency => (),
///         Question::PositionDiscovery => (),
///         Question::ExchangeCapture => (),
///         Question::FindingsExport => (),
///         Question::ByteDelivery => (),
///         Question::NativeMeasurement => (),
///         _ => (),
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_operation_account::*;
/// fn read(value: &Question) {
///     match value {
///         Question::Framing => (),
///         Question::ContractPreparation => (),
///         Question::SchemaJudgment => (),
///         Question::DocumentConstruction => (),
///         Question::TypedReading => (),
///         Question::PredicateJudgment => (),
///         Question::ResidentEncoding => (),
///         Question::NameJudgment => (),
///         Question::ReferenceBinding => (),
///         Question::RequestAdmission => (),
///         Question::ExecutablePreparation => (),
///         Question::FieldCompletion => (),
///         Question::SuppliedInvocation => (),
///         Question::BatchIntake => (),
///         Question::IndexLookup => (),
///         Question::CohortResolution => (),
///         Question::EnumerationEnd => (),
///         Question::HistoricalAssociation => (),
///         Question::AnswerConsistency => (),
///         Question::PositionDiscovery => (),
///         Question::ExchangeCapture => (),
///         Question::FindingsExport => (),
///         Question::ByteDelivery => (),
///         Question::NativeMeasurement => (),
///     }
/// }
/// ```
#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Question {
    /// Syntax and carrier framing.
    Framing,
    /// Contract and pattern preparation.
    ContractPreparation,
    /// Schema graph, checking and binding judgment.
    SchemaJudgment,
    /// Typed document construction.
    DocumentConstruction,
    /// Typed reading and value membership.
    TypedReading,
    /// Constraint and declared-reading judgment.
    PredicateJudgment,
    /// Resident encoding and materialization.
    ResidentEncoding,
    /// Name computation and checking.
    NameJudgment,
    /// Reference-position binding.
    ReferenceBinding,
    /// Request admission.
    RequestAdmission,
    /// Executable request preparation.
    ExecutablePreparation,
    /// Returned-field completion.
    FieldCompletion,
    /// Supplied-code invocation.
    SuppliedInvocation,
    /// Batch and stream-portion intake.
    BatchIntake,
    /// Key-indexed lookup.
    IndexLookup,
    /// Cohort judgment and set merge.
    CohortResolution,
    /// Enumeration-end judgment.
    EnumerationEnd,
    /// Historical association.
    HistoricalAssociation,
    /// Answer consistency and collected-order judgment.
    AnswerConsistency,
    /// Answer-level position discovery.
    PositionDiscovery,
    /// Exchange record capture.
    ExchangeCapture,
    /// Findings and exhaustion export.
    FindingsExport,
    /// Byte delivery.
    ByteDelivery,
    /// Native measurement.
    NativeMeasurement,
}

/// What the comparison refused
/// (´[DESIGN-dec:execution:question-exhaustion]´).
///
/// A caller cannot compare refused actions for equality
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn same(a: &Question, b: &Question) -> bool { a == b }
/// ```
///
/// ```compile_fail,E0369
/// use pn_operation_account::*;
/// fn same(a: &Refused, b: &Refused) -> bool { a == b }
/// ```
#[derive(Debug)]
pub enum Refused {
    /// An admission with its combined questions in no promised order.
    Admission(Vec<Question>),
    /// An increase of cover for a duty.
    CoverExtension,
    /// A deduction of either origin.
    Deduction,
}

/// A bounded observation of an exact amount
/// (´[DESIGN-def:execution:question-exhaustion-projection]´).
#[derive(Debug)]
pub enum Projection {
    /// An exact amount below two to the power 64.
    Exact(u64),
    /// A lower bound of two to the power 64 without an upper bound.
    AtLeast,
}

/// Some of the readings retained from a failed comparison
/// (´[DESIGN-dec:execution:question-exhaustion]´),
/// (´[DESIGN-sig:execution:account-snapshot-readings]´).
///
/// The library supplies this value
/// (´[DESIGN-dec:execution:provider-fixed-snapshots]´).
///
/// ```
/// use pn_operation_account::*;
/// fn keep(value: Refusal) -> Refusal { value }
/// ```
///
/// ```compile_fail,E0423
/// use pn_operation_account::*;
/// let _make = Refusal;
/// ```
pub struct Refusal(Box<Comparison>);

struct Comparison {
    identity: RefusalIdentity,
    dimension: Dimension,
    refused: Refused,
    spent: Amounts,
    held: Amounts,
    attempted: Amounts,
    ceiling: Allowance,
    selection: Allowance,
    deduction_only: bool,
    unfinished: Option<QuestionScope>,
    summary: Option<ExhaustionProjection>,
}

impl core::fmt::Debug for Refusal {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl Refusal {
    /// The retained identity of this refusal
    /// (´[DESIGN-dec:operation:export-after-refusal]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn identity(&self) -> &RefusalIdentity {
        &self.0.identity
    }

    /// The first dimension that refused the comparison
    /// (´[DESIGN-dec:execution:question-exhaustion]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn dimension(&self) -> Dimension {
        self.0.dimension
    }

    /// The admission, additional cover or deduction that did not fit
    /// (´[DESIGN-dec:execution:question-exhaustion]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn refused(&self) -> &Refused {
        &self.0.refused
    }

    /// Cumulative spent amounts at refusal, including the stated initial amounts
    /// (´[DESIGN-dec:execution:question-exhaustion]´), (´[DESIGN-dec:execution:entry-initial-spent]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn spent(&self) -> &Amounts {
        &self.0.spent
    }

    /// One sum per quantity at refusal. It leaves outstanding closing credit and unused cover indistinguishable
    /// (´[DESIGN-dec:execution:question-exhaustion]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn held(&self) -> &Amounts {
        &self.0.held
    }

    /// The entire increment or net deduction presented
    /// (´[DESIGN-dec:execution:question-exhaustion]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn attempted(&self) -> &Amounts {
        &self.0.attempted
    }

    /// The effective ceilings at the comparison
    /// (´[DESIGN-dec:execution:question-exhaustion]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn ceiling(&self) -> &Allowance {
        &self.0.ceiling
    }

    /// The selection refused at this observation
    /// (´[DESIGN-dec:execution:question-root-record]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn selection(&self) -> &Allowance {
        &self.0.selection
    }

    /// Whether a deduction alone remained
    /// (´[DESIGN-dec:execution:question-exhaustion]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn deduction_only(&self) -> bool {
        self.0.deduction_only
    }

    /// The semantic scope left unfinished, where present
    /// (´[DESIGN-dec:execution:question-exhaustion]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn unfinished(&self) -> Option<&QuestionScope> {
        self.0.unfinished.as_ref()
    }

    /// The bounded readings where the required codes are assigned
    /// (´[DESIGN-def:execution:question-exhaustion-projection]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn summary(&self) -> Option<&ExhaustionProjection> {
        self.0.summary.as_ref()
    }
}

/// The bounded quantities of one dimension at refusal
/// (´[DESIGN-def:execution:question-exhaustion-projection]´),
/// (´[DESIGN-sig:execution:account-snapshot-readings]´).
#[derive(Debug)]
pub struct ProjectedDimension {
    /// A finite ceiling, absent for an unbounded dimension.
    pub ceiling: Option<Projection>,
    /// Cumulative charges apart from the initial amounts.
    pub spent: Projection,
    /// Credit held at the comparison.
    pub held: Projection,
    /// The amount attempted, including a deduction where one was refused.
    pub attempted: Projection,
}

/// The local readings for the bounded summary of a refusal
/// (´[DESIGN-def:execution:question-exhaustion-projection]´).
///
/// The library supplies this value
/// (´[DESIGN-dec:execution:provider-fixed-snapshots]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &ExhaustionProjection) { let _ = &value.schedule(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &ExhaustionProjection) { let _ = &value.schedule; }
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &ExhaustionProjection) { let _ = &value.edition(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &ExhaustionProjection) { let _ = &value.edition; }
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &ExhaustionProjection) { let _ = &value.family(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &ExhaustionProjection) { let _ = &value.family; }
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &ExhaustionProjection) { let _ = &value.work(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &ExhaustionProjection) { let _ = &value.work; }
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &ExhaustionProjection) { let _ = &value.invocations(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &ExhaustionProjection) { let _ = &value.invocations; }
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn keep(value: ExhaustionProjection) -> ExhaustionProjection { value }
/// ```
///
/// ```compile_fail,E0451
/// use pn_operation_account::*;
/// fn make(value: ExhaustionProjection) -> ExhaustionProjection { ExhaustionProjection { ..value } }
/// ```
#[derive(Debug)]
pub struct ExhaustionProjection {
    schedule: u32,
    edition: u32,
    family: u16,
    work: ProjectedDimension,
    invocations: ProjectedDimension,
}

impl ExhaustionProjection {
    /// Registered schedule code
    /// (´[DESIGN-def:execution:question-exhaustion-projection]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    // Justified: The public design omits a promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn schedule(&self) -> u32 {
        self.schedule
    }

    /// Registered edition code
    /// (´[DESIGN-def:execution:question-exhaustion-projection]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    // Justified: The public design omits a promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn edition(&self) -> u32 {
        self.edition
    }

    /// The assigned family code in the summary edition
    /// (´[DESIGN-def:execution:question-exhaustion-projection]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    // Justified: The public design omits a promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn family(&self) -> u16 {
        self.family
    }

    /// Projected work amounts
    /// (´[DESIGN-def:execution:question-exhaustion-projection]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    // Justified: The public design omits a promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn work(&self) -> &ProjectedDimension {
        &self.work
    }

    /// Projected invocation amounts
    /// (´[DESIGN-def:execution:question-exhaustion-projection]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    // Justified: The public design omits a promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn invocations(&self) -> &ProjectedDimension {
        &self.invocations
    }
}

/// The first event that curtailed a question
/// (´[DESIGN-dec:execution:question-curtailment]´).
///
/// A reader cannot require a copy of the cause
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<StopCause>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<CurtailmentCause>();
/// ```
#[derive(Debug)]
pub enum CurtailmentCause {
    /// A failed allowance comparison.
    Refused(Refusal),
    /// An independent stop.
    Stopped(crate::StopCause),
    /// Observed cancellation.
    CancellationObserved,
}

/// The fixed evidence at the first curtailment of one question
/// (´[DESIGN-dec:operation:observation-snapshots]´),
/// (´[DESIGN-sig:execution:account-snapshot-readings]´).
///
/// The library supplies this value
/// (´[DESIGN-dec:execution:provider-fixed-snapshots]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &Curtailment) { let _ = &value.scope(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &Curtailment) { let _ = &value.scope; }
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &Curtailment) { let _ = &value.cause(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &Curtailment) { let _ = &value.cause; }
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &Curtailment) { let _ = &value.spent(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &Curtailment) { let _ = &value.spent; }
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &Curtailment) { let _ = &value.held(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &Curtailment) { let _ = &value.held; }
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &Curtailment) { let _ = &value.selection(); }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(value: &Curtailment) { let _ = &value.selection; }
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn keep(value: Curtailment) -> Curtailment { value }
/// ```
///
/// ```compile_fail,E0451
/// use pn_operation_account::*;
/// fn make(value: Curtailment) -> Curtailment { Curtailment { ..value } }
/// ```
pub struct Curtailment {
    scope: QuestionScope,
    cause: CurtailmentCause,
    spent: Amounts,
    held: Amounts,
    selection: Allowance,
}

impl Curtailment {
    /// The scope of the observed use
    /// (´[DESIGN-def:operation:observations]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    // Justified: The public design omits a promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn scope(&self) -> &QuestionScope {
        &self.scope
    }

    /// The event that closed the gate
    /// (´[DESIGN-dec:execution:question-curtailment]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    // Justified: The public design omits a promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn cause(&self) -> &CurtailmentCause {
        &self.cause
    }

    /// Cumulative charges at the first curtailment, including the stated initial amounts
    /// (´[DESIGN-dec:operation:observation-snapshots]´), (´[DESIGN-dec:execution:entry-initial-spent]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    // Justified: The public design omits a promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn spent(&self) -> &Amounts {
        &self.spent
    }

    /// One sum per quantity at the first curtailment. It leaves outstanding closing credit and unused cover indistinguishable
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    // Justified: The public design omits a promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn held(&self) -> &Amounts {
        &self.held
    }

    /// The selection at curtailment
    /// (´[DESIGN-dec:execution:question-reporting]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    // Justified: The public design omits a promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "Only a stored reading is promised")]
    pub fn selection(&self) -> &Allowance {
        &self.selection
    }
}

impl core::fmt::Debug for Curtailment {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

/// A fixed reading of the account without permission to charge it
/// (´[DESIGN-dec:execution:provider-fixed-snapshots]´).
///
/// ```
/// use pn_operation_account::*;
/// let _keep = Usage::clone;
/// ```
///
/// ```compile_fail,E0423
/// use pn_operation_account::*;
/// let _make = Usage;
/// ```
/// A reader cannot require `Copy` here
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<Usage>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Copy>() {}
/// require::<Usage>();
/// ```
/// A reader cannot require `PartialEq` here
/// (´[DESIGN-dec:operation:vocabulary-and-provider-home]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: PartialEq>() {}
/// require::<Natural>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: PartialEq>() {}
/// require::<Usage>();
/// ```
#[derive(Clone)]
pub struct Usage(Arc<Readings>);

struct Readings {
    schedule: ScheduleIdentity,
    selection: Allowance,
    scope: QuestionScope,
    initial_spent: InitialSpent,
    spent: Amounts,
    held: Amounts,
    completion: Completion,
    coverage: Vec<CoverageUnit>,
    curtailments: Vec<Curtailment>,
}

impl core::fmt::Debug for Usage {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

impl Usage {
    /// The retained schedule identity
    /// (´[DESIGN-dec:execution:question-edition]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn schedule(&self) -> &ScheduleIdentity {
        &self.0.schedule
    }

    /// The selection at this reading
    /// (´[DESIGN-dec:execution:question-reporting]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn selection(&self) -> &Allowance {
        &self.0.selection
    }

    /// The enclosing scope of the observed use
    /// (´[DESIGN-def:operation:observations]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn scope(&self) -> &QuestionScope {
        &self.0.scope
    }

    /// The stated initial amounts, apart from the operation's own charges
    /// (´[DESIGN-def:operation:observations]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn initial_spent(&self) -> &InitialSpent {
        &self.0.initial_spent
    }

    /// Cumulative charges including the stated initial amounts
    /// (´[DESIGN-def:operation:observations]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn spent(&self) -> &Amounts {
        &self.0.spent
    }

    /// One sum per quantity at this reading. It leaves outstanding closing credit and unused cover indistinguishable
    /// (´[DESIGN-def:operation:observations]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn held(&self) -> &Amounts {
        &self.0.held
    }

    /// The certified total or work reached, excluding the initial amounts
    /// (´[DESIGN-def:operation:observations]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn completion(&self) -> &Completion {
        &self.0.completion
    }

    /// Coverage fixed at the same reading
    /// (´[DESIGN-dec:execution:provider-fixed-snapshots]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn coverage(&self) -> &[CoverageUnit] {
        &self.0.coverage
    }

    /// First curtailments in no promised order. Refusal identities distinguish entries with refusals.
    /// At most one entry has another cause. All entries share the scope of the observed use
    /// (´[DESIGN-dec:operation:observation-snapshots]´),
    /// (´[DESIGN-sig:execution:account-snapshot-readings]´).
    #[must_use]
    pub fn curtailments(&self) -> &[Curtailment] {
        &self.0.curtailments
    }
}

#[cfg(test)]
pub mod tests {
    //! Exact evidence at separate readings (´[DESIGN-def:operation:observations]´).

    use super::*;
    use crate::Limit;

    fn selection() -> Allowance {
        Allowance {
            work: Limit::Bounded(Natural::from(17_u64)),
            invocations: Limit::Unbounded,
        }
    }

    /// One registration can accompany two different supplier formulas.
    /// ´test:unit:registration-does-not-erase-cost-identities´
    #[test]
    fn registration_does_not_erase_cost_identities() {
        let first = ScheduleIdentity {
            registration: Some((1, 7)),
            suppliers: BTreeSet::from(["shape", "shape-two"]),
        };
        let other = ScheduleIdentity {
            registration: Some((1, 7)),
            suppliers: BTreeSet::from(["shape", "shape-three"]),
        };
        assert_eq!(first.registration(), Some((1, 7)));
        assert_eq!(other.registration(), Some((1, 7)));
        assert_ne!(first, other);
        assert_eq!(
            first,
            ScheduleIdentity {
                registration: Some((1, 7)),
                suppliers: BTreeSet::from(["shape-two", "shape"]),
            }
        );
    }

    pub fn finished_reading() -> Usage {
        let mut fixed = cancelled_evidence();
        fixed.held.work = Natural::from(0_u64);
        fixed.completion = Completion::Certified(Amounts {
            work: Natural::from(5_u64),
            invocations: Natural::from(2_u64),
        });
        fixed.curtailments.clear();
        Usage(Arc::new(fixed))
    }

    pub fn cancelled_reading() -> Usage {
        let mut fixed = cancelled_evidence();
        fixed.spent.work = Natural::from(6_u64);
        fixed.spent.invocations = Natural::from(2_u64);
        fixed.held.work = Natural::from(4_u64);
        fixed.held.invocations = Natural::from(1_u64);
        fixed.completion = Completion::Reached(Amounts {
            work: Natural::from(3_u64),
            invocations: Natural::from(1_u64),
        });
        Usage(Arc::new(fixed))
    }

    fn cancelled_evidence() -> Readings {
        Readings {
            schedule: ScheduleIdentity {
                registration: Some((6, 2)),
                suppliers: BTreeSet::from(["shape"]),
            },
            selection: selection(),
            scope: crate::scope::tests::root(),
            initial_spent: InitialSpent {
                work: Natural::from(3_u64),
                invocations: Natural::from(1_u64),
            },
            spent: Amounts {
                work: Natural::from(8_u64),
                invocations: Natural::from(3_u64),
            },
            held: Amounts {
                work: Natural::from(2_u64),
                invocations: Natural::from(0_u64),
            },
            completion: Completion::Reached(Amounts {
                work: Natural::from(5_u64),
                invocations: Natural::from(2_u64),
            }),
            coverage: vec![crate::coverage::tests::completed_unit()],
            curtailments: vec![Curtailment {
                scope: crate::scope::tests::root(),
                cause: CurtailmentCause::CancellationObserved,
                spent: Amounts {
                    work: Natural::from(6_u64),
                    invocations: Natural::from(2_u64),
                },
                held: Amounts {
                    work: Natural::from(4_u64),
                    invocations: Natural::from(1_u64),
                },
                selection: selection(),
            }],
        }
    }

    /// The shared copy retains initial charges separately from reached work.
    /// ´test:unit:usage-copy-keeps-initial-and-reached-apart´
    #[test]
    fn usage_copy_keeps_initial_and_reached_apart() {
        let saved = Usage(Arc::new(cancelled_evidence()));
        let copy = saved.clone();
        assert!(Arc::ptr_eq(&copy.0, &saved.0));
        drop(saved);
        assert_eq!(copy.schedule().registration(), Some((6, 2)));
        assert_eq!(copy.schedule().suppliers(), &BTreeSet::from(["shape"]));
        assert_eq!(
            copy.selection(),
            &Allowance {
                work: Limit::Bounded(Natural::from(17_u64)),
                invocations: Limit::Unbounded
            }
        );
        assert_eq!(copy.scope().steps(), &[] as &[crate::ScopeStep]);
        assert_eq!(
            copy.initial_spent(),
            &InitialSpent {
                work: Natural::from(3_u64),
                invocations: Natural::from(1_u64)
            }
        );
        assert_eq!(
            copy.spent(),
            &Amounts {
                work: Natural::from(8_u64),
                invocations: Natural::from(3_u64)
            }
        );
        assert_eq!(
            copy.held(),
            &Amounts {
                work: Natural::from(2_u64),
                invocations: Natural::from(0_u64)
            }
        );
        assert!(
            matches!(copy.completion(), Completion::Reached(amounts) if amounts.work.as_u64() == Some(5) && amounts.invocations.as_u64() == Some(2))
        );
        assert_eq!(copy.coverage().len(), 1);
        for unit in copy.coverage() {
            assert_eq!(unit.status(), crate::CoverageStatus::Completed);
        }
        assert_eq!(copy.curtailments().len(), 1);
        for event in copy.curtailments() {
            assert!(matches!(event.cause(), CurtailmentCause::CancellationObserved));
            assert_eq!(event.spent().work.as_u64(), Some(6));
            assert_eq!(event.spent().invocations.as_u64(), Some(2));
            assert_eq!(event.held().work.as_u64(), Some(4));
            assert_eq!(event.held().invocations.as_u64(), Some(1));
        }
    }

    fn stored_refusal() -> Refusal {
        Refusal(Box::new(Comparison {
            identity: RefusalIdentity::fixture(),
            dimension: Dimension::Work,
            refused: Refused::Deduction,
            spent: Amounts {
                work: Natural::from(13_u64),
                invocations: Natural::from(2_u64),
            },
            held: Amounts {
                work: Natural::from(0_u64),
                invocations: Natural::from(0_u64),
            },
            attempted: Amounts {
                work: Natural::from(5_u64),
                invocations: Natural::from(0_u64),
            },
            ceiling: selection(),
            selection: Allowance {
                work: Limit::Bounded(Natural::from(11_u64)),
                invocations: Limit::Unbounded,
            },
            deduction_only: true,
            unfinished: None,
            summary: Some(ExhaustionProjection {
                schedule: 12,
                edition: 3,
                family: 8,
                work: ProjectedDimension {
                    ceiling: Some(Projection::Exact(17)),
                    spent: Projection::Exact(13),
                    held: Projection::Exact(0),
                    attempted: Projection::Exact(5),
                },
                invocations: ProjectedDimension {
                    ceiling: None,
                    spent: Projection::Exact(2),
                    held: Projection::Exact(0),
                    attempted: Projection::Exact(0),
                },
            }),
        }))
    }

    /// The comparison records a deduction alone and projects only finite ceilings.
    /// ´test:unit:refusal-lends-the-stored-comparison´
    #[test]
    fn refusal_lends_the_stored_comparison() {
        let refusal = stored_refusal();
        assert!(core::ptr::eq(refusal.identity(), &raw const refusal.0.identity));
        assert_eq!(refusal.dimension(), Dimension::Work);
        assert!(matches!(refusal.refused(), Refused::Deduction));
        assert_eq!(
            refusal.spent(),
            &Amounts {
                work: Natural::from(13_u64),
                invocations: Natural::from(2_u64)
            }
        );
        assert_eq!(
            refusal.held(),
            &Amounts {
                work: Natural::from(0_u64),
                invocations: Natural::from(0_u64)
            }
        );
        assert_eq!(
            refusal.attempted(),
            &Amounts {
                work: Natural::from(5_u64),
                invocations: Natural::from(0_u64)
            }
        );
        assert_eq!(refusal.ceiling(), &selection());
        assert_ne!(refusal.selection(), refusal.ceiling());
        assert!(refusal.deduction_only());
        assert!(refusal.unfinished().is_none());
        let Some(summary) = refusal.summary() else {
            assert!(refusal.summary().is_some(), "missing summary");
            return;
        };
        assert_eq!(summary.schedule(), 12);
        assert_eq!(summary.edition(), 3);
        assert_eq!(summary.family(), 8);
        assert!(summary.invocations().ceiling.is_none());
        assert!(matches!(summary.work().ceiling, Some(Projection::Exact(17))));
        assert!(matches!(summary.work().held, Projection::Exact(0)));
        assert!(matches!(summary.work().spent, Projection::Exact(13)));
        assert!(matches!(summary.work().attempted, Projection::Exact(5)));
        assert!(matches!(summary.invocations().spent, Projection::Exact(2)));
        assert!(matches!(summary.invocations().attempted, Projection::Exact(0)));

        let first = Curtailment {
            scope: crate::scope::tests::root(),
            cause: CurtailmentCause::Refused(refusal),
            spent: Amounts {
                work: Natural::from(13_u64),
                invocations: Natural::from(2_u64),
            },
            held: Amounts {
                work: Natural::from(0_u64),
                invocations: Natural::from(0_u64),
            },
            selection: Allowance {
                work: Limit::Bounded(Natural::from(11_u64)),
                invocations: Limit::Unbounded,
            },
        };
        assert!(
            matches!(first.cause(), CurtailmentCause::Refused(r) if r.deduction_only() && r.selection() == first.selection())
        );
        assert_eq!(first.scope().steps(), &[] as &[crate::ScopeStep]);
        assert_eq!(
            first.spent(),
            &Amounts {
                work: Natural::from(13_u64),
                invocations: Natural::from(2_u64)
            }
        );
        assert_eq!(
            first.held(),
            &Amounts {
                work: Natural::from(0_u64),
                invocations: Natural::from(0_u64)
            }
        );
        assert_eq!(first.selection().work, Limit::Bounded(Natural::from(11_u64)));
    }
}
