//! Native and erased byte services and their host declarations
//! (´[DESIGN-def:compatibility:public-homes-pn-adapters]´).
//!
//! A failed begin states which owner, if any, comes back. A session keeps its duty across
//! a borrowing call (´[DESIGN-sig:operation:source-wire-custody]´).
//!
//! A supplied hash binds a byte algorithm to its declaration (´[DESIGN-sig:adapters:hash-binding]´).

mod erased;
mod erased_sink;
mod erased_source;
mod erased_wire;
mod hash;
mod open;
mod returns;
mod sink;
mod source;
mod terms;
mod wire;

pub use erased::{
    ErasedAdapterFailure, ErasedEvidence, ErasedFuture, ErasedLoanSettlement, ErasedOctets, ErasedResidual,
    ErasedSourceSelection, SendErasedFuture, SendErasedLoanSettlement, SendErasedOctets,
};
pub use erased_sink::{
    ErasedOpenSink, ErasedSink, ErasedSinkConsumeClose, ErasedSinkRetainedClose, ErasedSinkSession, SendErasedOpenSink,
    SendErasedSink, SendErasedSinkConsumeClose, SendErasedSinkRetainedClose, SendErasedSinkSession,
};
pub use erased_source::{
    ErasedOpenSource, ErasedSource, ErasedSourceConsumeClose, ErasedSourceRetainedClose, ErasedSourceSession,
    SendErasedOpenSource, SendErasedSource, SendErasedSourceConsumeClose, SendErasedSourceRetainedClose, SendErasedSourceSession,
};
pub use erased_wire::{
    ErasedExchangeConsumeClose, ErasedExchangeRetainedClose, ErasedExchangeSession, ErasedOpenExchange, ErasedWire,
    SendErasedExchangeConsumeClose, SendErasedExchangeRetainedClose, SendErasedExchangeSession, SendErasedOpenExchange,
    SendErasedWire,
};
pub use hash::{ErasedHashBinding, HashBinding};
pub use open::{OpenSession, SessionEnd};

/// Shared operation vocabulary (´[DESIGN-dec:operation:vocabulary-and-provider-home]´).
pub mod operation {
    pub use pn_operation_account::{
        AdapterCall, AdapterKind, Allowance, Amounts, Attempt, AttemptError, AttemptPart, Blocker, CloseAuthority, CommonFinding,
        Completion, CostFormula, CoverageDesignation, CoveragePlace, CoverageRequest, CoverageStatus, CoverageUnit, Curtailment,
        CurtailmentCause, Dimension, Disposition, Ending, EntryRole, Established, EventPlace, ExhaustionProjection,
        HasAcceptance, HasContent, HasExecution, HasValue, HostWorkEntry, InclusionIdentity, InitialSpent, InvalidDescription,
        ItemPlace, Judgment, Limit, Natural, Obligation, Observations, Occurrence, Outcome, Outstanding, PathStep, PhasePosition,
        ProjectedDimension, Projection, Question, QuestionOrder, QuestionScope, Raise, Refusal, RefusalIdentity, Refused,
        RequestOrigin, RequestPlace, RootLevel, ScheduleIdentity, ScopeStep, SettledPlace, Settlement, SettlementExtract,
        SizeRefusal, StopCause, SubjectRoot, SupplierPublication, Usage,
    };
}

pub use returns::{
    AdapterConsumeClose, AdapterRelease, AdapterRetainedClose, CallFailure, Closed, ClosingForm, Returned, SelectedClose,
    SendSelectedClose, SendSessionConsumeClose, SendSessionRetainedClose, SessionConsumeClose, SessionRetainedClose,
};
pub use sink::{
    CloseAuthority, LoanSettlement, OfferedBytes, RetainedBytes, SendLoanSettlement, SendSink, SendSinkSession, SessionBinding,
    Sink, SinkLoan, SinkSession, SinkState,
};
pub use source::{
    AfterBatch, ByteSourceNext, ByteSourceSelection, ByteSourceSession, ContentKind, DeliveryForm, RequestedName,
    SendByteSourceSession, SendSource, Source, SourceEffect, SourceMember,
};
pub use terms::{ConsumerAdapter, DeliveryKind, SourceTerms, WireTerms};
pub use wire::{
    ExchangeNext, ExchangeSession, FramingStatus, MaterialStatus, SendExchangeSession, SendWire, Wire, WireReplies, WireRequest,
};

// Justified: Only signatures awaiting their bodies call this function.
#[expect(clippy::unimplemented, reason = "The signatures await their bodies")]
fn unwritten<T>(_operands: T) -> ! {
    unimplemented!()
}

type Begin<O, S, F> = Result<S, (F, Returned<O, S>)>;
