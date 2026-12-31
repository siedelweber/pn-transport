//! Shared case data and observations for transport facilities.
//!
//! The owner supplies the input, fault vocabulary and expectations. A case
//! records those choices. A snapshot holds evidence for a separate comparison.
//! A case built or changed by hand has not passed the owner's constructor checks.
//! A snapshot built or changed by hand identifies no observed occurrence
//! (´[DESIGN-dec:testing:carrier-fields-and-alternatives]´).

/// A case input, its deliberate variations and independently fixed expectations
/// (´[DESIGN-sig:testing:case-carrier]´).
///
/// With no fault selected, the input is `valid`. When `valid` holds a control
/// without a selected fault, `valid_neighbour` gives the `case_id` of the
/// separate valid case paired with that control.
///
/// ```
/// use pn_transport_test_data::TestCase;
///
/// let case = TestCase {
///     case_id: "one-byte",
///     grounds: "A single byte fits the buffer.",
///     valid_neighbour: "one-byte",
///     valid: vec![1_u8],
///     neighbours: vec![("empty", vec![])],
///     expected: [true, false],
///     releases: vec![],
/// };
/// assert_eq!(case.valid_neighbour, case.case_id);
/// ```
#[derive(Debug)]
pub struct TestCase<Input, Fault, Expected> {
    /// Identifier of this case.
    pub case_id: &'static str,
    /// Grounds for the expectation, independent of the observed result.
    pub grounds: &'static str,
    /// Identifier of the paired valid case, possibly this case itself.
    pub valid_neighbour: &'static str,
    /// Operation and circumstances used when no fault is selected.
    pub valid: Input,
    /// Each offered fault paired with the input that introduces it.
    pub neighbours: Vec<(Fault, Input)>,
    /// Expected outcomes and ordered observation boundaries for the selections.
    pub expected: Expected,
    /// Releases in the supplied role plan, empty when none are requested.
    pub releases: Vec<ReleaseStep>,
}

/// Evidence retained for one observation (´[DESIGN-sig:testing:snapshot-carrier]´).
///
/// Selecting a fault alone does not establish that it occurred. A snapshot
/// constructed by hand or changed afterwards identifies no observed occurrence.
///
/// ```
/// use pn_transport_test_data::{Completeness, Snapshot};
///
/// let snapshot = Snapshot {
///     case_id: "one-byte",
///     owner: "buffer",
///     selected_fault: None::<&str>,
///     reached_boundaries: vec!["read", "read"],
///     evidence: [1_u8],
///     completeness: Completeness::Complete,
/// };
/// assert_eq!(snapshot.reached_boundaries.len(), 2);
/// ```
#[derive(Debug)]
pub struct Snapshot<Fault, Boundary, Evidence> {
    /// Identifier of the exercised case.
    pub case_id: &'static str,
    /// Identifier of the owner responsible for this observation, even when several
    /// owners share a facility.
    pub owner: &'static str,
    /// Selected variation, if any.
    pub selected_fault: Option<Fault>,
    /// Reached role boundaries in occurrence order, including repetitions.
    pub reached_boundaries: Vec<Boundary>,
    /// Actual typed inputs, outputs or evidence handles for the assertion.
    pub evidence: Evidence,
    /// Completeness of this observation.
    pub completeness: Completeness,
}

/// A role occurrence in the owner's plan and its release token
/// (´[DESIGN-sig:testing:release-step]´).
///
/// The owner assigns the token its meaning in the finite plan. It measures no time.
///
/// ```
/// use pn_transport_test_data::ReleaseStep;
///
/// let step = ReleaseStep { role_occurrence: 2, token: 7 };
/// assert_eq!(step.token, 7);
/// ```
#[derive(Debug)]
pub struct ReleaseStep {
    /// Occurrence in the owner's role plan.
    pub role_occurrence: usize,
    /// Number identifying the release within the plan.
    pub token: usize,
}

/// Whether an observation is complete under the design's definition
/// (´[DESIGN-def:testing:completeness]´).
///
/// A result alone cannot establish completeness. Incomplete evidence cannot
/// establish the absence of an event.
///
/// ```
/// use pn_transport_test_data::{Completeness, IncompleteReason};
///
/// let state = Completeness::Incomplete { reason: IncompleteReason::Unreached };
/// let retained = match state {
///     Completeness::Complete => true,
///     Completeness::Incomplete { .. } => false,
/// };
/// assert!(!retained);
/// ```
#[derive(Debug, PartialEq, Eq)]
pub enum Completeness {
    /// The observation is complete.
    Complete,
    /// The observation is incomplete.
    Incomplete {
        /// Why the observation is incomplete.
        reason: IncompleteReason,
    },
}

/// A reason for an incomplete observation (´[DESIGN-def:testing:completeness]´).
///
/// Future reasons also indicate incomplete evidence. The variants prescribe
/// no precedence when several reasons apply.
///
/// ```
/// use pn_transport_test_data::IncompleteReason;
///
/// let reason = IncompleteReason::Loss;
/// assert_ne!(reason, IncompleteReason::RecordingFailure);
/// ```
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum IncompleteReason {
    /// Observation loss.
    Loss,
    /// A requested occurrence had not yet been reached when the snapshot was
    /// taken.
    Unreached,
    /// Recording the observation failed.
    RecordingFailure,
}
