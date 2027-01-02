//! Readings at a barrier and before it (´[DESIGN-def:operation:attempt]´)
//! (´[DESIGN-def:operation:observations]´)
//! (´[DESIGN-def:operation:independent-stop]´)
//! (´[DESIGN-def:operation:question-scope]´),
//! (´[DESIGN-dec:execution:question-exhaustion]´)
//! (´[DESIGN-def:execution:question-exhaustion-projection]´)
//! (´[DESIGN-dec:execution:question-curtailment]´).

use pn_operation_account::*;

/// Every terminal alternative is distinct from observed cancellation.
/// ´test:integration:terminal-events-have-closed-matches´
#[test]
fn terminal_events_have_closed_matches() {
    fn classify(ending: Ending) -> u8 {
        match ending {
            Ending::UnfinishedCancellationObserved => 0,
            Ending::Outcome(Outcome::Finished) => 1,
            Ending::Outcome(Outcome::Exhausted) => 2,
            Ending::Outcome(Outcome::Stopped(cause)) => match cause {
                StopCause::AdapterFailure { adapter, call } => {
                    assert_eq!(adapter, AdapterKind::Source);
                    assert_eq!(call, AdapterCall::Begin);
                    3
                }
                StopCause::SupplierViolation => 4,
                StopCause::RequestRefusal => 5,
            },
        }
    }

    let failure = StopCause::AdapterFailure {
        adapter: AdapterKind::Source,
        call: AdapterCall::Begin,
    };
    assert_eq!(classify(Ending::UnfinishedCancellationObserved), 0);
    assert_eq!(classify(Ending::Outcome(Outcome::Finished)), 1);
    assert_eq!(classify(Ending::Outcome(Outcome::Exhausted)), 2);
    assert_eq!(classify(Ending::Outcome(Outcome::Stopped(failure))), 3);
    assert_eq!(classify(Ending::Outcome(Outcome::Stopped(StopCause::SupplierViolation))), 4);
    assert_eq!(classify(Ending::Outcome(Outcome::Stopped(StopCause::RequestRefusal))), 5);
    assert_ne!(
        failure,
        StopCause::AdapterFailure {
            adapter: AdapterKind::Sink,
            call: AdapterCall::Begin
        }
    );
    assert_ne!(
        failure,
        StopCause::AdapterFailure {
            adapter: AdapterKind::Source,
            call: AdapterCall::Next
        }
    );
}

/// Named readings are shareable and the terminal choices are freely copied.
/// ´test:integration:account-readings-have-thread-and-retention-bounds´
#[test]
fn account_readings_have_thread_and_retention_bounds() {
    fn shared<T: core::fmt::Debug + Send + Sync>() {}
    fn free<T: Eq + Copy>() {}
    fn equal<T: Eq>() {}
    fn retain<T: Clone>() {}
    shared::<AdapterCall>();
    shared::<AdapterKind>();
    shared::<Ending>();
    shared::<Outcome>();
    shared::<StopCause>();
    shared::<InclusionIdentity>();
    shared::<PhasePosition>();
    shared::<QuestionScope>();
    shared::<ScopeStep>();
    shared::<Amounts>();
    shared::<Completion>();
    shared::<Curtailment>();
    shared::<CurtailmentCause>();
    shared::<ExhaustionProjection>();
    shared::<ProjectedDimension>();
    shared::<Projection>();
    shared::<Question>();
    shared::<Refusal>();
    shared::<Refused>();
    shared::<ScheduleIdentity>();
    shared::<Usage>();
    free::<AdapterCall>();
    free::<AdapterKind>();
    free::<Ending>();
    free::<Outcome>();
    free::<StopCause>();
    equal::<InclusionIdentity>();
    equal::<PhasePosition>();
    equal::<QuestionScope>();
    equal::<ScopeStep>();
    retain::<Usage>();
}

/// Swapping work and invocations changes the amounts. Reached and certified totals differ in kind.
/// ´test:integration:amounts-distinguish-dimensions-and-completion-kinds´
#[test]
fn amounts_distinguish_dimensions_and_completion_kinds() {
    let own = Amounts {
        work: Natural::from(1_u64),
        invocations: Natural::from(0_u64),
    };
    assert_eq!(own.work.as_u64(), Some(1));
    assert_eq!(own.invocations.as_u64(), Some(0));
    assert_eq!(own, own.clone());
    assert_ne!(
        own,
        Amounts {
            work: Natural::from(0_u64),
            invocations: Natural::from(1_u64)
        }
    );
    let reached = Completion::Reached(own.clone());
    assert_eq!(reached, reached.clone());
    assert_ne!(reached, Completion::Certified(own.clone()));
    assert_eq!(Question::Framing, Question::Framing);
    match Completion::Certified(own) {
        Completion::Certified(value) => assert_eq!(value.work.as_u64(), Some(1)),
        Completion::Reached(value) => assert_eq!(value.work.as_u64(), Some(0)),
    }
}

/// The host can exhaust each closed choice and read the payloads.
/// ´test:integration:refused-and-projected-choices-have-closed-matches´
#[test]
fn refused_and_projected_choices_have_closed_matches() {
    fn questions(value: &Refused) -> usize {
        match value {
            Refused::Admission(items) => items.len(),
            Refused::CoverExtension | Refused::Deduction => 0,
        }
    }

    fn bounded(amount: &Projection) -> Option<u64> {
        match amount {
            Projection::Exact(value) => Some(*value),
            Projection::AtLeast => None,
        }
    }

    fn observed(value: &CurtailmentCause) -> bool {
        match value {
            CurtailmentCause::Refused(failure) => failure.deduction_only(),
            CurtailmentCause::Stopped(_) => false,
            CurtailmentCause::CancellationObserved => true,
        }
    }

    assert_eq!(questions(&Refused::Admission(vec![Question::Framing])), 1);
    assert_eq!(questions(&Refused::Deduction), 0);
    assert_eq!(bounded(&Projection::Exact(u64::MAX)), Some(u64::MAX));
    assert_eq!(bounded(&Projection::AtLeast), None);
    assert!(observed(&CurtailmentCause::CancellationObserved));
}
