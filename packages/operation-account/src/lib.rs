//! Attempts, established values and observations (´[DESIGN-sig:operation:attempt-part]´).
//!
//! Question scopes, endings, and readings of spent and held amounts (´[DESIGN-def:operation:observations]´).
//!
//! Exact quantities, account selections, supplier publications, size refusals,
//! occurrences, places, designations, entry roles, invalid descriptions,
//! dispositions, coverage, the common part of a finding and refusal identities
//! (´[DESIGN-dec:operation:vocabulary-and-provider-home]´)
//! (´[DESIGN-def:compatibility:public-homes-pn-operation-account]´)
//! (´[DESIGN-dec:operation:export-after-refusal]´).
//!
//! A limit gives permission. The host states an initial amount for work or
//! invocations. It counts as spent and certifies no earlier work
//! (´[DESIGN-dec:execution:entry-initial-spent]´). A raise adds permission on the same account.
//!
//! A supplier publishes a cost identity, a domain and the terms of a formula.
//! The publication describes the terms without evaluating them
//! (´[DESIGN-sig:adapters:supplier-publication]´).

mod numbers;
mod publication;

pub use numbers::{Allowance, Dimension, HostWorkEntry, InitialSpent, Limit, Natural, Raise, SizeRefusal};
pub use publication::{CostFormula, SupplierPublication};

mod attempt;
mod coverage;
mod ending;
mod established;
mod finding;
mod judgment;
mod occurrence;
mod place;
mod refusal;
mod scope;
mod settlement;
mod usage;

pub use attempt::{Attempt, AttemptError, AttemptPart, HasAcceptance, HasContent, HasExecution, HasValue};
pub use coverage::{
    Blocker, CoverageDesignation, CoveragePlace, CoverageRequest, CoverageUnit, Obligation, RequestOrigin, RequestPlace,
};
pub use ending::{AdapterCall, AdapterKind, Ending, Outcome, StopCause};
pub use established::{Established, Observations};
pub use finding::CommonFinding;
pub use judgment::{CoverageStatus, Disposition, EntryRole, InvalidDescription, Judgment};
pub use occurrence::{Occurrence, PathStep, RootLevel, SubjectRoot};
pub use place::{EventPlace, ItemPlace, QuestionOrder, SettledPlace};
pub use refusal::RefusalIdentity;
pub use scope::{InclusionIdentity, PhasePosition, QuestionScope, ScopeStep};
pub use settlement::{CloseAuthority, Outstanding, Settlement, SettlementExtract};
pub use usage::{
    Amounts, Completion, Curtailment, CurtailmentCause, ExhaustionProjection, ProjectedDimension, Projection, Question, Refusal,
    Refused, ScheduleIdentity, Usage,
};

// Justified: Only signatures awaiting their bodies call this function.
#[expect(clippy::unimplemented, reason = "Only the public signatures and stored readings are built")]
fn unwritten<T>(_operands: T) -> ! {
    unimplemented!()
}
