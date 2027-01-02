//! Paths of enclosing questions (´[DESIGN-def:operation:question-scope]´).

use crate::Natural;

/// The entry family selected by the root
/// (´[DESIGN-tab:execution:question-inclusion]´).
///
/// Equality compares the entry family selected by the root. Where that family
/// is left open, so is equality of these coordinates, even inside a scope
/// (´[DESIGN-dec:execution:attribution-phase-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn compare(a: &InclusionIdentity, b: &InclusionIdentity) -> bool { a == b }
/// ```
///
/// ```compile_fail,E0369
/// use pn_operation_account::*;
/// fn compare(a: &InclusionIdentity, b: &InclusionIdentity) -> bool { a < b }
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn read(family: InclusionIdentity) {
///     match family {
///         InclusionIdentity::NativeValueModelEntrance => (),
///         InclusionIdentity::SyntaxEntrance => (),
///         InclusionIdentity::StandaloneClosedPatternPreparation => (),
///         InclusionIdentity::ContractDocumentDefinitionPreparation => (),
///         InclusionIdentity::ConstructArtifact => (),
///         InclusionIdentity::ReadArtifact => (),
///         InclusionIdentity::SchemaGraphCheckingServiceBinding => (),
///         InclusionIdentity::RequestPreparation => (),
///         InclusionIdentity::Execute => (),
///         InclusionIdentity::LiveFollowAndTypedRead => (),
///         InclusionIdentity::ResidentExamination => (),
///         InclusionIdentity::AcquiringCheckingPreparation => (),
///         InclusionIdentity::AskCheckOrRemoteTypedFollow => (),
///         InclusionIdentity::Capture => (),
///         InclusionIdentity::FindingsExport => (),
///         InclusionIdentity::Delivery => (),
///         InclusionIdentity::PreparedPatternApplication => (),
///         InclusionIdentity::CheckedAssociation => (),
///         InclusionIdentity::StandaloneNaming => (),
///         InclusionIdentity::ReferenceBinding => (),
///         InclusionIdentity::EvidencedCohort => (),
///         _ => (),
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_operation_account::*;
/// fn read(family: InclusionIdentity) {
///     match family {
///         InclusionIdentity::NativeValueModelEntrance => (),
///         InclusionIdentity::SyntaxEntrance => (),
///         InclusionIdentity::StandaloneClosedPatternPreparation => (),
///         InclusionIdentity::ContractDocumentDefinitionPreparation => (),
///         InclusionIdentity::ConstructArtifact => (),
///         InclusionIdentity::ReadArtifact => (),
///         InclusionIdentity::SchemaGraphCheckingServiceBinding => (),
///         InclusionIdentity::RequestPreparation => (),
///         InclusionIdentity::Execute => (),
///         InclusionIdentity::LiveFollowAndTypedRead => (),
///         InclusionIdentity::ResidentExamination => (),
///         InclusionIdentity::AcquiringCheckingPreparation => (),
///         InclusionIdentity::AskCheckOrRemoteTypedFollow => (),
///         InclusionIdentity::Capture => (),
///         InclusionIdentity::FindingsExport => (),
///         InclusionIdentity::Delivery => (),
///         InclusionIdentity::PreparedPatternApplication => (),
///         InclusionIdentity::CheckedAssociation => (),
///         InclusionIdentity::StandaloneNaming => (),
///         InclusionIdentity::ReferenceBinding => (),
///         InclusionIdentity::EvidencedCohort => (),
///     }
/// }
/// ```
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
/// require::<InclusionIdentity>();
/// ```
///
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
/// require::<InclusionIdentity>();
/// ```
#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum InclusionIdentity {
    /// Native value/model entrance.
    NativeValueModelEntrance,
    /// Syntax entrance.
    SyntaxEntrance,
    /// Standalone closed pattern preparation.
    StandaloneClosedPatternPreparation,
    /// Contract/document-definition preparation.
    ContractDocumentDefinitionPreparation,
    /// Construct artifact.
    ConstructArtifact,
    /// Read artifact.
    ReadArtifact,
    /// Schema graph/checking/service binding.
    SchemaGraphCheckingServiceBinding,
    /// Request preparation.
    RequestPreparation,
    /// Execute.
    Execute,
    /// Live follow and typed read.
    LiveFollowAndTypedRead,
    /// Resident examination.
    ResidentExamination,
    /// Acquiring checking preparation.
    AcquiringCheckingPreparation,
    /// Ask/check or remote typed follow.
    AskCheckOrRemoteTypedFollow,
    /// Capture.
    Capture,
    /// Findings/export.
    FindingsExport,
    /// Delivery.
    Delivery,
    /// Prepared pattern application.
    PreparedPatternApplication,
    /// Checked association.
    CheckedAssociation,
    /// Standalone naming.
    StandaloneNaming,
    /// Reference binding.
    ReferenceBinding,
    /// Evidenced cohort.
    EvidencedCohort,
}

/// The written place of a phase within an entry family
/// (´[DESIGN-def:execution:attribution-phase-position]´).
///
/// Positions compare equal exactly when their steps agree. Where a family or its numbers remain open,
/// the meaning of equality remains open too
/// (´[DESIGN-dec:execution:attribution-phase-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn compare(a: &PhasePosition, b: &PhasePosition) -> bool { a == b }
/// ```
///
/// ```compile_fail,E0369
/// use pn_operation_account::*;
/// fn compare(a: &PhasePosition, b: &PhasePosition) -> bool { a < b }
/// ```
///
/// A reader cannot inspect the individual steps of a phase position
/// (´[DESIGN-dec:execution:attribution-phase-readings]´).
///
/// ```
/// use pn_operation_account::*;
/// fn same(a: &PhasePosition, b: &PhasePosition) -> bool { a == b }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::*;
/// fn read(a: &PhasePosition) { let _ = &a.steps; }
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn keep(p: &PhasePosition) -> &PhasePosition { p }
/// ```
///
/// ```compile_fail,E0451
/// use pn_operation_account::*;
/// fn make() -> PhasePosition { PhasePosition { steps: Vec::new() } }
/// ```
///
/// A loan of a position carries no copy promise
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<Natural>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<PhasePosition>();
/// ```
#[derive(Eq, PartialEq)]
pub struct PhasePosition {
    steps: Vec<Natural>,
}

impl core::fmt::Debug for PhasePosition {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::unwritten((self, formatter))
    }
}

/// One step from an enclosing question to a question within it
/// (´[DESIGN-def:operation:question-scope]´).
///
/// A caller can write a numbered selection step
/// (´[DESIGN-def:operation:question-scope]´).
///
/// ```
/// use pn_operation_account::*;
/// let step = ScopeStep::Selected(Natural::from(2_u64));
/// ```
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
/// require::<ScopeStep>();
/// ```
///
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
/// require::<ScopeStep>();
/// ```
///
/// A match leaves room for further alternatives
/// (´[DESIGN-verif:compatibility:public-alternative-controls]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &ScopeStep) {
///     match value {
///         ScopeStep::Selected(_) => (),
///         ScopeStep::Input(_) => (),
///         ScopeStep::Occurrence(_) => (),
///         ScopeStep::Phase { .. } => (),
///         _ => (),
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_operation_account::*;
/// fn read(value: &ScopeStep) {
///     match value {
///         ScopeStep::Selected(_) => (),
///         ScopeStep::Input(_) => (),
///         ScopeStep::Occurrence(_) => (),
///         ScopeStep::Phase { .. } => (),
///     }
/// }
/// ```
#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ScopeStep {
    /// Selection position from zero.
    Selected(Natural),
    /// Position from zero of a role, a place within that role or a link in a chain.
    /// A role and the place within it take consecutive input steps, role first.
    /// (´[DESIGN-def:operation:question-scope]´).
    Input(Natural),
    /// Position of a subject from zero. Beneath an input this counts members across all batches.
    /// (´[DESIGN-dec:operation:subject-root-readings]´),
    /// (´[DESIGN-def:operation:question-scope]´).
    Occurrence(Natural),
    /// A phase within its family.
    Phase {
        /// The family of the root.
        inclusion: InclusionIdentity,
        /// The written place of the phase.
        position: PhasePosition,
    },
}

/// The path from Root to the question under observation
/// (´[DESIGN-def:operation:question-scope]´).
///
/// A scope cannot be copied independently
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn keep(path: &QuestionScope) -> &QuestionScope { path }
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<QuestionScope>();
/// ```
///
///
/// Equal scopes have equal steps. They can belong to different operations, different events of a subscription
/// or different items of a receiving session
/// (´[DESIGN-def:operation:question-scope]´).
///
/// ```
/// use pn_operation_account::*;
/// fn compare(a: &QuestionScope, b: &QuestionScope) -> bool { a == b }
/// ```
///
/// ```compile_fail,E0369
/// use pn_operation_account::*;
/// fn compare(a: &QuestionScope, b: &QuestionScope) -> bool { a < b }
/// ```
///
/// ```
/// use pn_operation_account::*;
/// fn read(scope: &QuestionScope) -> &[ScopeStep] { scope.steps() }
/// ```
///
/// ```compile_fail,E0451
/// use pn_operation_account::*;
/// fn make() -> QuestionScope { QuestionScope { steps: Vec::new() } }
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct QuestionScope {
    steps: Vec<ScopeStep>,
}

impl QuestionScope {
    /// Steps from the outermost question, empty at Root
    /// (´[DESIGN-def:operation:question-scope]´).
    #[must_use]
    pub fn steps(&self) -> &[ScopeStep] {
        &self.steps
    }
}

#[cfg(test)]
pub mod tests {
    //! Stored paths (´[DESIGN-def:operation:question-scope]´).

    use super::*;

    /// A stored root for the snapshot cases (´[DESIGN-def:operation:question-scope]´).
    pub fn root() -> QuestionScope {
        QuestionScope { steps: Vec::new() }
    }

    /// A selection followed by an input lends its two positions outside first.
    /// ´test:unit:scope-lends-outer-steps-first´
    #[test]
    fn scope_lends_outer_steps_first() {
        let root = root();
        assert_eq!(root.steps(), &[] as &[ScopeStep]);
        let nested = QuestionScope {
            steps: vec![
                ScopeStep::Selected(Natural::from(2_u64)),
                ScopeStep::Input(Natural::from(1_u64)),
            ],
        };
        assert_ne!(root, nested);
        assert!(matches!(nested.steps(), [ScopeStep::Selected(a), ScopeStep::Input(b)]
            if a.as_u64() == Some(2) && b.as_u64() == Some(1)));
    }
}
